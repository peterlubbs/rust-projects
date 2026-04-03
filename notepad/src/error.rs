use thiserror::Error;

pub type NoteId = String;

#[derive(Debug, Error)]
pub enum NoteError {
    #[error("note '{0}' not found")]
    NotFound(NoteId),

    #[error("storage directory could not be created: {0}")]
    StorageInit(#[source] std::io::Error),

    #[error("note data is corrupt: {0}")]
    Corrupt(#[from] serde_json::Error),

    #[error("index is corrupt or missing")]
    IndexCorrupt,

    #[error("editor exited with non-zero status")]
    EditorFailed,

    #[error("$EDITOR is not set and no fallback editor was found")]
    NoEditor,

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}
