mod cli;
mod display;
mod editor;
mod error;
mod note;
mod store;

use anyhow::{Context, Result};
use clap::Parser;
use cli::{Cli, Commands, SortBy};
use directories::ProjectDirs;
use dialoguer::Confirm;

fn main() {
    if let Err(e) = run() {
        eprintln!("error: {:#}", e);
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();

    let dirs = ProjectDirs::from("", "", "rnote")
        .context("could not determine data directory")?;
    let data_dir = dirs.data_dir();

    let store = store::NoteStore::open(data_dir)?;

    match cli.command {
        Commands::New { title } => cmd_new(&store, title),
        Commands::List { tag, sort } => cmd_list(&store, tag, sort),
        Commands::Show { id } => cmd_show(&store, id),
        Commands::Edit { id } => cmd_edit(&store, id),
        Commands::Delete { id, force } => cmd_delete(&store, id, force),
        Commands::Tag { id, tag } => cmd_tag(&store, id, tag),
        Commands::Search { query } => cmd_search(&store, query),
    }
}

fn cmd_new(store: &store::NoteStore, title: String) -> Result<()> {
    let mut note = note::Note::new(&title);

    match editor::edit(&note.body)? {
        Some(body) => {
            note.body = body;
            store.save(&note)?;
            println!("Created note {} ('{}')", &note.id[..8], note.title);
        }
        None => {
            store.save(&note)?;
            println!("Created note {} ('{}') with empty body", &note.id[..8], note.title);
        }
    }
    Ok(())
}

fn cmd_list(store: &store::NoteStore, tag: Option<String>, sort: SortBy) -> Result<()> {
    let mut entries = store.list()?;

    if let Some(ref tag_filter) = tag {
        let t = tag_filter.to_lowercase();
        entries.retain(|e| e.tags.iter().any(|tag| tag == &t));
    }

    match sort {
        SortBy::Date => entries.sort_by(|a, b| b.modified.cmp(&a.modified)),
        SortBy::Title => entries.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase())),
    }

    display::print_list(&entries);
    Ok(())
}

fn cmd_show(store: &store::NoteStore, id: String) -> Result<()> {
    let id = store.resolve_id(&id)?;
    let note = store.load(&id)?;
    display::print_note(&note);
    Ok(())
}

fn cmd_edit(store: &store::NoteStore, id: String) -> Result<()> {
    let id = store.resolve_id(&id)?;
    let mut note = store.load(&id)?;

    match editor::edit(&note.body)? {
        Some(body) => {
            note.body = body;
            note.modified = chrono::Utc::now();
            store.save(&note)?;
            println!("Saved '{}'", note.title);
        }
        None => {
            println!("No changes.");
        }
    }
    Ok(())
}

fn cmd_delete(store: &store::NoteStore, id: String, force: bool) -> Result<()> {
    let id = store.resolve_id(&id)?;
    let note = store.load(&id)?;

    if !force {
        let confirmed = Confirm::new()
            .with_prompt(format!("Delete '{}'?", note.title))
            .default(false)
            .interact()
            .context("confirmation prompt failed")?;

        if !confirmed {
            println!("Aborted.");
            return Ok(());
        }
    }

    store.delete(&id)?;
    println!("Deleted '{}'.", note.title);
    Ok(())
}

fn cmd_tag(store: &store::NoteStore, id: String, tag: String) -> Result<()> {
    let id = store.resolve_id(&id)?;
    store.add_tag(&id, &tag)?;
    println!("Tagged with '{}'.", tag);
    Ok(())
}

fn cmd_search(store: &store::NoteStore, query: String) -> Result<()> {
    let results = store.search(&query)?;
    display::print_search_results(&results, &query);
    Ok(())
}
