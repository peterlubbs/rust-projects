use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "note", version, about = "A terminal-based notepad")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Create a new note and open it in $EDITOR
    New {
        /// Title of the note
        title: String,
    },

    /// List all notes
    List {
        /// Filter by tag
        #[arg(long)]
        tag: Option<String>,

        /// Sort by field
        #[arg(long, value_name = "FIELD", default_value = "date")]
        sort: SortBy,
    },

    /// Print a note to stdout
    Show {
        /// Note ID (or unique prefix)
        id: String,
    },

    /// Reopen a note in $EDITOR
    Edit {
        /// Note ID (or unique prefix)
        id: String,
    },

    /// Delete a note (prompts for confirmation)
    Delete {
        /// Note ID (or unique prefix)
        id: String,

        /// Skip confirmation prompt
        #[arg(long, short)]
        force: bool,
    },

    /// Attach a tag to a note
    Tag {
        /// Note ID (or unique prefix)
        id: String,
        /// Tag to attach
        tag: String,
    },

    /// Full-text search across titles and bodies
    Search {
        /// Search query
        query: String,
    },
}

#[derive(Clone, clap::ValueEnum)]
pub enum SortBy {
    Date,
    Title,
}
