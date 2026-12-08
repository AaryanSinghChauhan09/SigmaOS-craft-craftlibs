#![forbid(unsafe_code)]
//! sigmaos-craft-craftlibs — craft shared libraries CLI.
//!
//! Subcommands exercise the real library domains:
//!   asset — register/list/query the asset library
//!   color — hex/HSL conversion, mixing, contrast
//!   geom  — evaluate cubic Bézier curves, measure length

use clap::{Parser, Subcommand};
use sigmaos_craft_craftlibs::asset::{Asset, AssetKind, AssetLibrary};
use sigmaos_craft_craftlibs::color::Color;
use sigmaos_craft_craftlibs::geom::{bezier_eval, bezier_length, Point};
use std::process::exit;

#[derive(Parser)]
#[command(
    name = "sigmaos-craft-craftlibs",
    about = "Craft shared asset, color, and geometry libraries for SigmaOS"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Asset library operations
    Asset {
        #[command(subcommand)]
        cmd: AssetCmd,
    },
    /// Color operations
    Color {
        #[command(subcommand)]
        cmd: ColorCmd,
    },
    /// Geometry operations
    Geom {
        #[command(subcommand)]
        cmd: GeomCmd,
    },
}

#[derive(Subcommand)]
enum AssetCmd {
    /// Add an asset: id hash kind path bytes [tags...]
    Add {
        id: String,
        hash: String,
        kind: String,
        path: String,
        #[arg(long, default_value_t = 0)]
        byte_len: u64,
        #[arg(last = true)]
        tags: Vec<String>,
    },
    /// List registered assets
    List,
    /// Find assets by tag
    Tag { tag: String },
    /// Show duplicate-content groups
    Dupes,
}

#[derive(Subcommand)]
enum ColorCmd {
    /// Convert #hex to HSL
    Hsl { hex: String },
    /// Mix two hex colors at t (0.0-1.0)
    Mix { a: String, b: String, t: f32 },
    /// WCAG contrast ratio between two hex colors
    Contrast { a: String, b: String },
}

#[derive(Subcommand)]
enum GeomCmd {
    /// Evaluate cubic Bézier at t: x0 y0 x1 y1 x2 y2 x3 y3 t
    Bezier {
        x0: f64,
        y0: f64,
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        x3: f64,
        y3: f64,
        t: f64,
    },
    /// Approximate arc length of a cubic Bézier (same args as bezier)
    BezierLen {
        x0: f64,
        y0: f64,
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        x3: f64,
        y3: f64,
        #[arg(long, default_value_t = 64)]
        samples: usize,
    },
}

fn store_path() -> std::path::PathBuf {
    let base = std::env::var_os("XDG_STATE_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".local/state"))
        })
        .unwrap_or_else(|| std::path::PathBuf::from("/tmp"));
    base.join("sigmaos/craftlibs/assets.json")
}

fn asset_cmd(cmd: AssetCmd) -> Result<(), String> {
    let path = store_path();
    let mut lib = AssetLibrary::load(&path).map_err(|e| e.to_string())?;
    match cmd {
        AssetCmd::Add {
            id,
            hash,
            kind,
            path: asset_path,
            tags,
            byte_len,
        } => {
            let kind = AssetKind::parse(&kind).ok_or_else(|| format!("unknown kind: {kind}"))?;
            lib.register(Asset {
                id: id.clone(),
                hash,
                kind,
                path: asset_path,
                tags,
                byte_len,
            })
            .map_err(|e| e.to_string())?;
            lib.save(&path).map_err(|e| e.to_string())?;
            println!("registered {id} ({} assets total)", lib.len());
        }
        AssetCmd::List => {
            for a in lib.all() {
                println!(
                    "{:<20} {:<9} {} [{}]",
                    a.id,
                    format!("{:?}", a.kind),
                    a.path,
                    a.tags.join(",")
                );
            }
            println!("-- {} assets", lib.len());
        }
        AssetCmd::Tag { tag } => {
            for a in lib.by_tag(&tag) {
                println!("{} {}", a.id, a.path);
            }
        }
        AssetCmd::Dupes => {
            let mut seen = std::collections::BTreeSet::new();
            for a in lib.all() {
                if !seen.insert(a.hash.clone()) {
                    continue;
                }
                let group = lib.duplicates(&a.hash);
                if group.len() > 1 {
                    println!("{}: {}", a.hash, group.join(", "));
                }
            }
        }
    }
    Ok(())
}

fn main() {
    let cli = Cli::parse();
    let result = match cli.cmd {
        Commands::Asset { cmd } => asset_cmd(cmd),
        Commands::Color { cmd } => match cmd {
            ColorCmd::Hsl { hex } => Color::from_hex(&hex)
                .map(|c| {
                    let h = c.to_hsl();
                    println!("{} -> h={:.1} s={:.1} l={:.1}", c.to_hex(), h.h, h.s, h.l)
                })
                .map_err(|e| e.to_string()),
            ColorCmd::Mix { a, b, t } => {
                let (ca, cb) = (Color::from_hex(&a), Color::from_hex(&b));
                match (ca, cb) {
                    (Ok(ca), Ok(cb)) => {
                        println!("{}", ca.mix(&cb, t).to_hex());
                        Ok(())
                    }
                    (Err(e), _) | (_, Err(e)) => Err(e.to_string()),
                }
            }
            ColorCmd::Contrast { a, b } => {
                let (ca, cb) = (Color::from_hex(&a), Color::from_hex(&b));
                match (ca, cb) {
                    (Ok(ca), Ok(cb)) => {
                        println!("{:.2}:1", ca.contrast_ratio(&cb));
                        Ok(())
                    }
                    (Err(e), _) | (_, Err(e)) => Err(e.to_string()),
                }
            }
        },
        Commands::Geom { cmd } => match cmd {
            GeomCmd::Bezier {
                x0,
                y0,
                x1,
                y1,
                x2,
                y2,
                x3,
                y3,
                t,
            } => {
                let p = bezier_eval(
                    Point::new(x0, y0),
                    Point::new(x1, y1),
                    Point::new(x2, y2),
                    Point::new(x3, y3),
                    t,
                );
                println!("{:.4},{:.4}", p.x, p.y);
                Ok(())
            }
            GeomCmd::BezierLen {
                x0,
                y0,
                x1,
                y1,
                x2,
                y2,
                x3,
                y3,
                samples,
            } => {
                let len = bezier_length(
                    Point::new(x0, y0),
                    Point::new(x1, y1),
                    Point::new(x2, y2),
                    Point::new(x3, y3),
                    samples,
                );
                println!("{len:.4}");
                Ok(())
            }
        },
    };
    if let Err(e) = result {
        eprintln!("sigmaos-craft-craftlibs: {e}");
        exit(1);
    }
}
