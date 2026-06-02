//! Sentence library: the English text the user types, its Chinese translation,
//! and per-sentence vocabulary glosses surfaced on the reveal screen.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Word {
    /// The English word as it appears in the sentence.
    pub word: String,
    /// Chinese gloss / definition.
    pub gloss: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sentence {
    /// English sentence the user types.
    pub en: String,
    /// Chinese translation revealed after typing.
    pub zh: String,
    /// Notable vocabulary the user can save for review.
    #[serde(default)]
    pub words: Vec<Word>,
}

/// Baked-in library so the binary runs from anywhere without a data file.
const EMBEDDED: &str = include_str!("../../../data/sentences.json");

/// Load sentences, preferring an editable `./data/sentences.json` in the
/// current directory, falling back to the embedded copy.
pub fn load_sentences() -> Vec<Sentence> {
    if let Ok(text) = std::fs::read_to_string("data/sentences.json") {
        if let Ok(list) = serde_json::from_str::<Vec<Sentence>>(&text) {
            if !list.is_empty() {
                return list;
            }
        }
    }
    serde_json::from_str(EMBEDDED).expect("embedded sentences.json must be valid JSON")
}
