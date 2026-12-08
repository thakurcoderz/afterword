mod list;
pub mod mcp;
mod model;
mod prompt;
mod run;

use std::io::Write;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

use crate::config::Config;
use crate::services::ModelClient;
use crate::support::Result;
use crate::{App, connect};

#[derive(Debug, Parser)]
#[command(
    name = "afterword",
    about = "Turn Hex meeting transcripts into action items and more"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// List Hex meetings, newest first, with the generators that already ran.
    List,
    /// Run generators on one meeting. This sends its transcript to the configured Claude model.
    Run {
        id: String,
        /// Comma-separated generator ids; the enabled ones (summary, actions by default) when omitted.
        #[arg(long = "gen", value_delimiter = ',')]
        generators: Vec<String>,
        /// Use this model for this run only, instead of the saved default.
        #[arg(long)]
        model: Option<String>,
        /// Run again even if this model already ran on this transcript.
        #[arg(long)]
        force: bool,
    },
    /// Show the default model, or save a new one (e.g. claude-sonnet-5-5).
    Model { id: Option<String> },
    /// Show a generator's system prompt, or replace it with your own.
    Prompt {
        generator: String,
        /// Save the prompt in this file ("-" reads stdin) as the generator's system prompt.
        #[arg(long, conflicts_with = "reset")]
        set: Option<std::path::PathBuf>,
        /// Go back to the built-in prompt.
        #[arg(long)]
        reset: bool,
        /// Include this generator when `run` names none.
        #[arg(long, conflicts_with = "disable")]
        enable: bool,
        /// Leave this generator out unless `run --gen` names it.
        #[arg(long)]
        disable: bool,
    },
    /// MCP server over stdio for AI agents: `claude mcp add afterword -- afterword mcp`.
    Mcp,
}

pub async fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = async {
        let app = connect(Config::from_env()?).await?;
        dispatch(&app, cli, &mut std::io::stdout().lock()).await
    };

    match result.await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("afterword: {error}");
            ExitCode::FAILURE
        }
    }
}

pub async fn dispatch<M: ModelClient>(app: &App<M>, cli: Cli, out: &mut impl Write) -> Result<()> {
    match cli.command {
        Command::List => list::handle(app, out).await,
        Command::Run {
            id,
            generators,
            model,
            force,
        } => run::handle(app, &id, &generators, model.as_deref(), force, out).await,
        Command::Model { id } => model::handle(app, id.as_deref(), out).await,
        Command::Prompt {
            generator,
            set,
            reset,
            enable,
            disable,
        } => {
            let enabled = (enable || disable).then_some(enable);
            prompt::handle(app, &generator, set.as_deref(), reset, enabled, out).await
        }
        Command::Mcp => mcp::handle(app, out).await,
    }
}
