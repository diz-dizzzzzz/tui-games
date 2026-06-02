//! All rendering. One `draw` entry point that dispatches per screen.

use ratatui::{
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Padding, Paragraph, Wrap},
    Frame,
};

use super::app::{App, Screen};

pub fn draw(f: &mut Frame, app: &App) {
    let area = f.area();
    match app.screen {
        Screen::Typing => draw_typing(f, app, area),
        Screen::Reveal => draw_reveal(f, app, area),
        Screen::Finished => draw_finished(f, app, area),
    }
}

fn draw_typing(f: &mut Frame, app: &App, area: Rect) {
    let rows = Layout::vertical([
        Constraint::Length(3), // header
        Constraint::Min(5),    // text to type
        Constraint::Length(3), // live stats
    ])
    .split(area);

    let header = Paragraph::new(Line::from(vec![
        Span::styled(
            " ⌨  English Typing ",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!(" · Sentence {}/{}", app.index + 1, app.sentences.len()),
            Style::default().fg(Color::DarkGray),
        ),
    ]))
    .block(Block::default().borders(Borders::ALL).title(" tui-typing "));
    f.render_widget(header, rows[0]);

    let text = Paragraph::new(Line::from(typing_spans(app)))
        .wrap(Wrap { trim: false })
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Type this — finish to reveal the translation ")
                .padding(Padding::new(1, 1, 1, 1)),
        );
    f.render_widget(text, rows[1]);

    let stats = Paragraph::new(Line::from(vec![
        Span::styled(
            format!(" WPM {:>3.0} ", app.live_wpm()),
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled("│", Style::default().fg(Color::DarkGray)),
        Span::styled(
            format!(" Accuracy {:>3.0}% ", app.live_accuracy()),
            Style::default().fg(Color::Green),
        ),
        Span::styled("│", Style::default().fg(Color::DarkGray)),
        Span::styled(
            format!(" Time {:>4.0}s ", app.elapsed_secs()),
            Style::default().fg(Color::Yellow),
        ),
        Span::styled("│", Style::default().fg(Color::DarkGray)),
        Span::styled(
            " Tab redo · Esc quit ",
            Style::default().fg(Color::DarkGray),
        ),
    ]))
    .block(Block::default().borders(Borders::ALL));
    f.render_widget(stats, rows[2]);
}

/// One styled span per character of the target sentence.
fn typing_spans(app: &App) -> Vec<Span<'static>> {
    let target: Vec<char> = app.current().en.chars().collect();
    let typed: Vec<char> = app.input.chars().collect();
    let mut spans = Vec::with_capacity(target.len());

    for (i, &tc) in target.iter().enumerate() {
        let style = if i < typed.len() {
            if typed[i] == tc {
                Style::default().fg(Color::Green)
            } else {
                Style::default()
                    .fg(Color::Red)
                    .add_modifier(Modifier::UNDERLINED | Modifier::BOLD)
            }
        } else if i == typed.len() {
            // cursor
            Style::default().fg(Color::Black).bg(Color::White)
        } else {
            Style::default().fg(Color::DarkGray)
        };
        spans.push(Span::styled(tc.to_string(), style));
    }
    spans
}

fn draw_reveal(f: &mut Frame, app: &App, area: Rect) {
    let s = app.current();
    let rows = Layout::vertical([
        Constraint::Length(3), // result line
        Constraint::Length(4), // english + translation
        Constraint::Min(4),    // vocabulary
        Constraint::Length(3), // footer
    ])
    .split(area);

    let (wpm, acc, secs) = app
        .last_result
        .as_ref()
        .map(|r| (r.wpm, r.accuracy, r.seconds))
        .unwrap_or((0.0, 0.0, 0.0));

    let result = Paragraph::new(Line::from(vec![
        Span::styled(
            " ✓ Done  ",
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(format!("WPM {:.0}   ", wpm), Style::default().fg(Color::Cyan)),
        Span::styled(
            format!("Accuracy {:.0}%   ", acc),
            Style::default().fg(Color::Green),
        ),
        Span::styled(format!("Time {:.1}s", secs), Style::default().fg(Color::Yellow)),
    ]))
    .block(Block::default().borders(Borders::ALL).title(" Result "));
    f.render_widget(result, rows[0]);

    let translation = Paragraph::new(vec![
        Line::from(Span::styled(
            s.en.clone(),
            Style::default().fg(Color::Gray),
        )),
        Line::from(Span::styled(
            s.zh.clone(),
            Style::default()
                .fg(Color::Magenta)
                .add_modifier(Modifier::BOLD),
        )),
    ])
    .wrap(Wrap { trim: false })
    .block(Block::default().borders(Borders::ALL).title(" Translation "));
    f.render_widget(translation, rows[1]);

    let mut lines: Vec<Line> = Vec::new();
    if s.words.is_empty() {
        lines.push(Line::from(Span::styled(
            "（本句没有标注生词）",
            Style::default().fg(Color::DarkGray),
        )));
    } else {
        for (i, w) in s.words.iter().enumerate() {
            let selected = i == app.word_selected;
            let saved = app.word_saved.get(i).copied().unwrap_or(false);

            let base = if selected {
                Style::default().fg(Color::Black).bg(Color::White)
            } else {
                Style::default()
            };
            let star_style = if saved {
                base.fg(Color::Yellow).add_modifier(Modifier::BOLD)
            } else {
                base.fg(Color::DarkGray)
            };

            lines.push(Line::from(vec![
                Span::styled(
                    format!(" {} {} ", if selected { "▶" } else { " " }, if saved { "★" } else { "☆" }),
                    star_style,
                ),
                Span::styled(
                    format!("{:<16}", w.word),
                    base.add_modifier(Modifier::BOLD),
                ),
                Span::styled(w.gloss.clone(), base),
            ]));
        }
    }
    let vocab = Paragraph::new(lines).block(
        Block::default()
            .borders(Borders::ALL)
            .title(" 生词 Vocabulary  (↑↓ select · Space star · Enter next) "),
    );
    f.render_widget(vocab, rows[2]);

    let saved_count = app.word_saved.iter().filter(|x| **x).count();
    let footer = Paragraph::new(Line::from(vec![
        Span::styled(
            format!(" {} 个词将加入复习清单 ", saved_count),
            Style::default().fg(Color::Yellow),
        ),
        Span::styled("│", Style::default().fg(Color::DarkGray)),
        Span::styled(
            " Enter 下一句 · Space 收藏生词 · Esc 退出 ",
            Style::default().fg(Color::DarkGray),
        ),
    ]))
    .block(Block::default().borders(Borders::ALL));
    f.render_widget(footer, rows[3]);
}

fn draw_finished(f: &mut Frame, app: &App, area: Rect) {
    let avg_wpm = if app.completed > 0 {
        app.sum_wpm / app.completed as f64
    } else {
        0.0
    };
    let avg_acc = if app.completed > 0 {
        app.sum_acc / app.completed as f64
    } else {
        0.0
    };

    let lines = vec![
        Line::from(""),
        Line::from(Span::styled(
            "练习完成! 🎉",
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(format!("完成句子      {}", app.completed)),
        Line::from(format!("平均 WPM      {:.0}", avg_wpm)),
        Line::from(format!("平均准确率    {:.0}%", avg_acc)),
        Line::from(format!("复习清单生词  {}", app.review.items.len())),
        Line::from(""),
        Line::from(Span::styled(
            "r 重新开始 · q 退出",
            Style::default().fg(Color::DarkGray),
        )),
    ];

    let summary = Paragraph::new(lines)
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Session Summary "),
        );
    f.render_widget(summary, area);
}
