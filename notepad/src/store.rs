use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use chrono::Utc;

use crate::{
    error::NoteError,
    note::{Note, NoteEntry, NoteId},
};

const INDEX_FILE: &str = "index.json";

pub struct NoteStore {
    dir: PathBuf,
}

impl NoteStore {
    /// Open (or create) a store rooted at `dir`.
    pub fn open(dir: impl AsRef<Path>) -> Result<Self> {
        let dir = dir.as_ref().to_path_buf();
        std::fs::create_dir_all(&dir)
            .map_err(NoteError::StorageInit)
            .context("initialising note store")?;
        Ok(Self { dir })
    }

    // ── index helpers ──────────────────────────────────────────────────────

    fn index_path(&self) -> PathBuf {
        self.dir.join(INDEX_FILE)
    }

    fn note_path(&self, id: &str) -> PathBuf {
        self.dir.join(format!("{}.json", id))
    }

    pub fn load_index(&self) -> Result<Vec<NoteEntry>> {
        let path = self.index_path();
        if !path.exists() {
            return Ok(vec![]);
        }
        let raw = std::fs::read_to_string(&path)
            .context("reading index.json")?;
        let entries: Vec<NoteEntry> = serde_json::from_str(&raw)
            .map_err(|_| NoteError::IndexCorrupt)
            .context("parsing index.json")?;
        Ok(entries)
    }

    fn save_index(&self, entries: &[NoteEntry]) -> Result<()> {
        let raw = serde_json::to_string_pretty(entries)?;
        std::fs::write(self.index_path(), raw).context("writing index.json")
    }

    // ── CRUD ───────────────────────────────────────────────────────────────

    pub fn save(&self, note: &Note) -> Result<()> {
        let raw = serde_json::to_string_pretty(note)?;
        std::fs::write(self.note_path(&note.id), raw)
            .context("writing note file")?;

        let mut index = self.load_index()?;
        if let Some(entry) = index.iter_mut().find(|e| e.id == note.id) {
            *entry = NoteEntry::from(note);
        } else {
            index.push(NoteEntry::from(note));
        }
        self.save_index(&index)
    }

    pub fn load(&self, id: &str) -> Result<Note> {
        let path = self.note_path(id);
        if !path.exists() {
            return Err(NoteError::NotFound(id.to_string()).into());
        }
        let raw = std::fs::read_to_string(&path)
            .with_context(|| format!("reading note {}", id))?;
        let note: Note = serde_json::from_str(&raw)
            .map_err(NoteError::Corrupt)
            .with_context(|| format!("parsing note {}", id))?;
        Ok(note)
    }

    pub fn delete(&self, id: &str) -> Result<()> {
        let path = self.note_path(id);
        if !path.exists() {
            return Err(NoteError::NotFound(id.to_string()).into());
        }
        std::fs::remove_file(&path)
            .with_context(|| format!("deleting note {}", id))?;

        let mut index = self.load_index()?;
        index.retain(|e| e.id != id);
        self.save_index(&index)
    }

    pub fn add_tag(&self, id: &NoteId, tag: &str) -> Result<()> {
        let mut note = self.load(id)?;
        let tag = tag.to_lowercase();
        if !note.tags.contains(&tag) {
            note.tags.push(tag);
            note.modified = Utc::now();
            self.save(&note)?;
        }
        Ok(())
    }

    // ── querying ───────────────────────────────────────────────────────────

    pub fn list(&self) -> Result<Vec<NoteEntry>> {
        self.load_index()
    }

    /// Case-insensitive substring search across titles and bodies.
    /// Titles are checked from the index; bodies are loaded lazily only when
    /// the title does not match.
    pub fn search(&self, query: &str) -> Result<Vec<Note>> {
        let q = query.to_lowercase();
        let index = self.load_index()?;
        let mut results = Vec::new();
        for entry in &index {
            if entry.title.to_lowercase().contains(&q) {
                results.push(self.load(&entry.id)?);
            } else {
                let note = self.load(&entry.id)?;
                if note.body.to_lowercase().contains(&q) {
                    results.push(note);
                }
            }
        }
        Ok(results)
    }

    /// Resolve a partial ID prefix to a full ID, or return the input unchanged
    /// if it already matches exactly.
    pub fn resolve_id(&self, partial: &str) -> Result<String> {
        let index = self.load_index()?;

        // Exact match first
        if index.iter().any(|e| e.id == partial) {
            return Ok(partial.to_string());
        }

        // Prefix match
        let matches: Vec<_> = index
            .iter()
            .filter(|e| e.id.starts_with(partial))
            .collect();

        match matches.len() {
            0 => Err(NoteError::NotFound(partial.to_string()).into()),
            1 => Ok(matches[0].id.clone()),
            _ => anyhow::bail!(
                "ambiguous id prefix '{}' matches {} notes; be more specific",
                partial,
                matches.len()
            ),
        }
    }
}
