#![forbid(unsafe_code)]
//! sigmaos-craft-craftlibs — registry CLI for SigmaOS craft libraries.

use clap::{Parser, Subcommand};
use sigmaos_craft_craftlibs::{ComponentEntry, ComponentRegistry};
use std::process::exit;

const ENTRIES: &[(&str, &str, &[&str])] = &[
    ("craft-3d", "3D modeling", &["3d", "modeling", "blender"]),
    ("craft-ani", "Animation", &["animation", "2d"]),
    ("craft-art", "Digital art", &["art", "paint"]),
    ("craft-cad", "CAD", &["cad", "engineering"]),
    ("craft-deck", "Presentations", &["slides", "deck"]),
    ("craft-design", "Graphic design", &["design", "layout"]),
    ("craft-effect", "Video effects", &["video", "effects"]),
    ("craft-fig", "Diagrams", &["diagram", "flowchart"]),
    ("craft-film", "Filmmaking", &["video", "film"]),
    ("craft-font", "Typography", &["fonts", "type"]),
    ("craft-grid", "Spreadsheets", &["grid", "spreadsheet"]),
    ("craft-light", "Photo editing", &["photo", "raw"]),
    ("craft-pdf", "PDF tools", &["pdf", "documents"]),
    ("craft-photo", "Photography", &["photo", "raw"]),
    ("craft-print", "Print layout", &["print", "layout"]),
    ("craft-sound", "Audio production", &["audio", "music"]),
    ("craft-vector", "Vector graphics", &["vector", "svg"]),
    ("craft-voice", "Voice/audio", &["audio", "voice"]),
    ("craft-word", "Word processing", &["documents", "writing"]),
];

#[derive(Parser)]
#[command(
    name = "sigmaos-craft-craftlibs",
    about = "Craft shared media and geometry libraries for SigmaOS"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// List registered craft components
    List,
    /// Show registry status
    Status,
    /// Show details for one component
    Info { id: String },
}

fn registry() -> ComponentRegistry {
    let mut reg = ComponentRegistry::new();
    for (id, label, tags) in ENTRIES {
        if let Ok(mut e) = ComponentEntry::new(id, label) {
            for t in *tags {
                e.add_tag(t);
            }
            let _ = reg.register(e);
        }
    }
    reg
}

fn main() {
    let cli = Cli::parse();
    let reg = registry();
    match cli.cmd {
        Commands::List => {
            for (id, label, _) in ENTRIES {
                println!("  {id:16} {label}");
            }
        }
        Commands::Status => println!(
            "sigmaos-craft-craftlibs: {} components, {} registered",
            ENTRIES.len(),
            ENTRIES.len()
        ),
        Commands::Info { id } => match reg.get(&id) {
            Ok(e) => println!(
                "{} — {} (status: {:?}, tags: {:?})",
                e.id, e.label, e.status, e.tags
            ),
            Err(e) => {
                eprintln!("sigmaos-craft-craftlibs: {e}");
                exit(1);
            }
        },
    }
}
