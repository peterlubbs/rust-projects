use std::io::IsTerminal;

use chrono::{DateTime, Local, Utc};
use colored::Colorize;

use crate::note::{Note, NoteEntry};

fn is_tty() -> bool {
    std::io::stdout().is_terminal()
}

pub fn print_list(entries: &[NoteEntry]) {
    if entries.is_empty() {
        println!("No notes found.");
        return;
    }

    // Column widths
    let id_width = 8; // show first 8 chars of UUID
    let title_width = entries.iter().map(|e| e.title.len()).max().unwrap_or(10).max(5).min(40);

    if is_tty() {
        println!(
            "{:<id_width$}  {:<title_width$}  {:<19}  {}",
            "ID".bold(),
            "TITLE".bold(),
            "MODIFIED".bold(),
            "TAGS".bold(),
            id_width = id_width,
            title_width = title_width,
        );
        println!("{}", "─".repeat(id_width + 2 + title_width + 2 + 19 + 2 + 20).dimmed());
    } else {
        println!(
            "{:<id_width$}  {:<title_width$}  {:<19}  {}",
            "ID",
            "TITLE",
            "MODIFIED",
            "TAGS",
            id_width = id_width,
            title_width = title_width,
        );
    }

    for entry in entries {
        let id_short = &entry.id[..id_width.min(entry.id.len())];
        let title = truncate(&entry.title, title_width);
        let modified = fmt_datetime(entry.modified);
        let tags = if entry.tags.is_empty() {
            "—".to_string()
        } else {
            entry.tags.join(", ")
        };

        if is_tty() {
            println!(
                "{:<id_width$}  {:<title_width$}  {}  {}",
                id_short.cyan(),
                title,
                modified.dimmed(),
                tags.yellow(),
                id_width = id_width,
                title_width = title_width,
            );
        } else {
            println!(
                "{:<id_width$}  {:<title_width$}  {}  {}",
                id_short,
                title,
                modified,
                tags,
                id_width = id_width,
                title_width = title_width,
            );
        }
    }
}

pub fn print_note(note: &Note) {
    if is_tty() {
        println!("{}", note.title.bold().underline());
        println!(
            "{} {} · {} {}",
            "id:".dimmed(),
            note.id.cyan(),
            "modified:".dimmed(),
            fmt_datetime(note.modified).dimmed(),
        );
        if !note.tags.is_empty() {
            println!("{} {}", "tags:".dimmed(), note.tags.join(", ").yellow());
        }
        println!();
    } else {
        println!("# {}", note.title);
        println!("id: {}  modified: {}", note.id, fmt_datetime(note.modified));
        if !note.tags.is_empty() {
            println!("tags: {}", note.tags.join(", "));
        }
        println!();
    }
    println!("{}", note.body);
}

pub fn print_search_results(notes: &[Note], query: &str) {
    if notes.is_empty() {
        println!("No notes matched '{}'.", query);
        return;
    }
    let header = format!("{} result(s) for '{}':", notes.len(), query);
    if is_tty() {
        println!("{}", header.bold());
    } else {
        println!("{}", header);
    }
    println!();
    for note in notes {
        print_note(note);
        println!("{}", "─".repeat(40));
    }
}

fn fmt_datetime(dt: DateTime<Utc>) -> String {
    let local: DateTime<Local> = dt.into();
    local.format("%Y-%m-%d %H:%M").to_string()
}

fn truncate(s: &str, max: usize) -> String {
    if s.len() <= max {
        s.to_string()
    } else {
        format!("{}…", &s[..max.saturating_sub(1)])
    }
}
