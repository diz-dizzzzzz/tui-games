//! Application state and input handling — the typing engine, WPM/accuracy
//! tracking, and the screen-by-screen state machine.

use std::time::Instant;

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::content::{load_sentences, Sentence};
use super::review::ReviewList;

/// Which screen is currently active.
pub enum Screen {
    /// User is typing the current English sentence.
    Typing,
    /// Sentence finished: show translation + vocabulary to save.
    Reveal,
    /// All sentences done: session summary.
    Finished,
}

/// Per-sentence result, shown on the reveal screen.
pub struct SentenceResult {
    pub wpm: f64,
    pub accuracy: f64,
    pub seconds: f64,
}

pub struct App {
    pub sentences: Vec<Sentence>,
    pub index: usize,
    pub screen: Screen,
    pub review: ReviewList,
    pub should_quit: bool,

    // --- typing state ---
    pub input: String,
    pub started_at: Option<Instant>,
    pub total_keystrokes: usize,
    pub correct_keystrokes: usize,

    // --- reveal state ---
    pub last_result: Option<SentenceResult>,
    pub word_selected: usize,
    pub word_saved: Vec<bool>,

    // --- session totals ---
    pub completed: usize,
    pub sum_wpm: f64,
    pub sum_acc: f64,
}

impl App {
    pub fn new() -> Self {
        let sentences = load_sentences();
        assert!(!sentences.is_empty(), "sentence library is empty");
        Self {
            sentences,
            index: 0,
            screen: Screen::Typing,
            review: ReviewList::load(),
            should_quit: false,
            input: String::new(),
            started_at: None,
            total_keystrokes: 0,
            correct_keystrokes: 0,
            last_result: None,
            word_selected: 0,
            word_saved: Vec::new(),
            completed: 0,
            sum_wpm: 0.0,
            sum_acc: 0.0,
        }
    }

    pub fn current(&self) -> &Sentence {
        let i = self.index.min(self.sentences.len().saturating_sub(1));
        &self.sentences[i]
    }

    // --- live metrics (used on the typing screen) ---

    pub fn elapsed_secs(&self) -> f64 {
        self.started_at
            .map(|t| t.elapsed().as_secs_f64())
            .unwrap_or(0.0)
    }

    /// Count of characters typed so far that match the target at their position.
    fn correct_so_far(&self) -> usize {
        self.current()
            .en
            .chars()
            .zip(self.input.chars())
            .filter(|(t, i)| t == i)
            .count()
    }

    pub fn live_wpm(&self) -> f64 {
        let secs = self.elapsed_secs();
        if secs <= 0.0 {
            return 0.0;
        }
        // Standard: one "word" == 5 characters.
        (self.correct_so_far() as f64 / 5.0) / (secs / 60.0)
    }

    pub fn live_accuracy(&self) -> f64 {
        if self.total_keystrokes == 0 {
            return 100.0;
        }
        self.correct_keystrokes as f64 / self.total_keystrokes as f64 * 100.0
    }

    // --- input handling ---

    pub fn on_key(&mut self, key: KeyEvent) {
        // Ctrl-C always quits.
        if key.modifiers.contains(KeyModifiers::CONTROL) {
            if let KeyCode::Char('c') = key.code {
                self.should_quit = true;
                return;
            }
        }

        match self.screen {
            Screen::Typing => self.on_key_typing(key),
            Screen::Reveal => self.on_key_reveal(key),
            Screen::Finished => self.on_key_finished(key),
        }
    }

    fn on_key_typing(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => self.should_quit = true,
            KeyCode::Backspace => {
                self.input.pop();
            }
            KeyCode::Tab => self.restart_sentence(),
            KeyCode::Char(c) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.type_char(c);
            }
            _ => {}
        }
    }

    fn on_key_reveal(&mut self, key: KeyEvent) {
        let word_count = self.current().words.len();
        match key.code {
            KeyCode::Esc => self.should_quit = true,
            KeyCode::Up | KeyCode::Char('k') => {
                self.word_selected = self.word_selected.saturating_sub(1);
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if word_count > 0 && self.word_selected + 1 < word_count {
                    self.word_selected += 1;
                }
            }
            KeyCode::Char(' ') => {
                if let Some(flag) = self.word_saved.get_mut(self.word_selected) {
                    *flag = !*flag;
                }
            }
            KeyCode::Enter => self.next_sentence(),
            _ => {}
        }
    }

    fn on_key_finished(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => self.should_quit = true,
            KeyCode::Char('r') => self.restart_session(),
            _ => {}
        }
    }

    fn type_char(&mut self, c: char) {
        if self.started_at.is_none() {
            self.started_at = Some(Instant::now());
        }

        let target: Vec<char> = self.current().en.chars().collect();
        let pos = self.input.chars().count();
        if pos >= target.len() {
            return; // sentence already complete
        }

        self.total_keystrokes += 1;
        if c == target[pos] {
            self.correct_keystrokes += 1;
        }
        self.input.push(c);

        if self.input.chars().count() >= target.len() {
            self.finish_sentence();
        }
    }

    fn finish_sentence(&mut self) {
        let secs = self.elapsed_secs().max(0.001);
        let correct = self.correct_so_far();
        let wpm = (correct as f64 / 5.0) / (secs / 60.0);
        let acc = self.live_accuracy();

        self.completed += 1;
        self.sum_wpm += wpm;
        self.sum_acc += acc;
        self.last_result = Some(SentenceResult {
            wpm,
            accuracy: acc,
            seconds: secs,
        });

        self.word_saved = vec![false; self.current().words.len()];
        self.word_selected = 0;
        self.screen = Screen::Reveal;
    }

    /// Clear typed input and timer for the current sentence (Tab to redo).
    fn restart_sentence(&mut self) {
        self.input.clear();
        self.started_at = None;
        self.total_keystrokes = 0;
        self.correct_keystrokes = 0;
    }

    fn next_sentence(&mut self) {
        // Commit any starred words to the persistent review list.
        let words = self.current().words.clone();
        let mut changed = false;
        for (i, w) in words.iter().enumerate() {
            if self.word_saved.get(i).copied().unwrap_or(false) {
                self.review.add(w);
                changed = true;
            }
        }
        if changed {
            self.review.save();
        }

        self.index += 1;
        self.restart_sentence();
        self.last_result = None;

        if self.index >= self.sentences.len() {
            self.screen = Screen::Finished;
        } else {
            self.screen = Screen::Typing;
        }
    }

    fn restart_session(&mut self) {
        self.index = 0;
        self.completed = 0;
        self.sum_wpm = 0.0;
        self.sum_acc = 0.0;
        self.last_result = None;
        self.restart_sentence();
        self.screen = Screen::Typing;
    }
}
