#![forbid(unsafe_code)]
use clap::{Parser, Subcommand};
#[derive(Parser)]
#[command(name = "sigmaos-craft-craftlibs", about = "Craft shared media and geometry libraries for SigmaOS")]
struct Cli { #[command(subcommand)] cmd: Commands }
#[derive(Subcommand)]
enum Commands { List, Status }
fn main() {
    let cli = Cli::parse();
    match cli.cmd {
        Commands::List   => println!("sigmaos-craft-craftlibs: no entries configured."),
        Commands::Status => println!("sigmaos-craft-craftlibs: ready."),
    }
}
