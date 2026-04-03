use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

pub type NoteId = String;

/// Full note stored on disk as `<id>.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Note {
    pub id: NoteId,
    pub title: String,
    pub body: String,
    pub tags: Vec<String>,
    pub created: DateTime<Utc>,
    pub modified: DateTime<Utc>,
}

impl Note {
    pub fn new(title: impl Into<String>) -> Self {
        let now = Utc::now();
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            title: title.into(),
            body: String::new(),
            tags: vec![],
            created: now,
            modified: now,
        }
    }

    pub fn word_count(&self) -> usize {
        self.body.split_whitespace().count()
    }
}

/// Lightweight summary stored in `index.json` so `list` never loads bodies.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoteEntry {
    pub id: NoteId,
    pub title: String,
    pub tags: Vec<String>,
    pub created: DateTime<Utc>,
    pub modified: DateTime<Utc>,
}

impl From<&Note> for NoteEntry {
    fn from(n: &Note) -> Self {
        Self {
            id: n.id.clone(),
            title: n.title.clone(),
            tags: n.tags.clone(),
            created: n.created,
            modified: n.modified,
        }
    }
}
