use std::{env, fs, process::Command};

use anyhow::{Context, Result};
use tempfile::NamedTempFile;

use crate::error::NoteError;

/// Write `content` to a temp file, open it in `$EDITOR`, and return the
/// (possibly edited) contents. Returns `None` if the content was unchanged.
pub fn edit(content: &str) -> Result<Option<String>> {
    let editor = find_editor()?;

    // Write current content to a temp file.
    let mut tmp = NamedTempFile::new().context("creating temp file")?;
    use std::io::Write as _;
    write!(tmp, "{}", content).context("writing to temp file")?;
    tmp.flush().context("flushing temp file")?;

    let path = tmp.path().to_path_buf();

    let status = Command::new(&editor)
        .arg(&path)
        .status()
        .with_context(|| format!("launching editor '{}'", editor))?;

    if !status.success() {
        return Err(NoteError::EditorFailed.into());
    }

    let edited = fs::read_to_string(&path).context("reading edited temp file")?;

    if edited == content {
        Ok(None)
    } else {
        Ok(Some(edited))
    }
}

fn find_editor() -> Result<String> {
    if let Ok(e) = env::var("VISUAL") {
        if !e.is_empty() {
            return Ok(e);
        }
    }
    if let Ok(e) = env::var("EDITOR") {
        if !e.is_empty() {
            return Ok(e);
        }
    }
    // Fallback: try common editors in order.
    for candidate in ["nano", "vi", "vim"] {
        if which_exists(candidate) {
            return Ok(candidate.to_string());
        }
    }
    Err(NoteError::NoEditor.into())
}

fn which_exists(cmd: &str) -> bool {
    Command::new("which")
        .arg(cmd)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}
