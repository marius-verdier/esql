pub mod cli;
pub mod datasource;
pub mod parser;

use crate::cli::commands::manager::CommandManager;
use crate::cli::shell::{args::ShellArgs, builder::ShellBuilder};
use crate::cli::ui::print_welcome_banner;
use anyhow::Result;
use clap::Parser;

#[tokio::main]
async fn main() -> Result<()> {
    let args = ShellArgs::parse();
    let manager = CommandManager::new();

    let mut builder = ShellBuilder::default().set_manager(manager).build();

    let version = env!("CARGO_PKG_VERSION");
    print_welcome_banner(version);

    let code = builder.repl("csv://").await?;

    std::process::exit(code);
}
