//! Persistent vocabulary review list. Words the user stars on the reveal
//! screen are accumulated here and saved to disk between sessions.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::content::Word;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewItem {
    pub word: String,
    pub gloss: String,
    /// How many times the user has saved this word.
    pub count: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReviewList {
    pub items: Vec<ReviewItem>,
}

fn review_path() -> PathBuf {
    let mut p = dirs::data_dir().unwrap_or_else(|| PathBuf::from("."));
    p.push("tui-games");
    let _ = std::fs::create_dir_all(&p);
    p.push("review.json");
    p
}

impl ReviewList {
    pub fn load() -> Self {
        review_path()
            .pipe_read()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(review_path(), json);
        }
    }

    /// Add a word (or bump its count if already present).
    pub fn add(&mut self, w: &Word) {
        if let Some(item) = self.items.iter_mut().find(|i| i.word == w.word) {
            item.count += 1;
        } else {
            self.items.push(ReviewItem {
                word: w.word.clone(),
                gloss: w.gloss.clone(),
                count: 1,
            });
        }
    }
}

/// Tiny helper so `load` reads cleanly without a `PathBuf` extension trait crate.
trait PipeRead {
    fn pipe_read(&self) -> Option<String>;
}
impl PipeRead for PathBuf {
    fn pipe_read(&self) -> Option<String> {
        std::fs::read_to_string(self).ok()
    }
}
