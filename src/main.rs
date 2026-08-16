mod auth;
mod client;
mod config;
mod error;
mod server;
mod services;
mod tools;

use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "widiadocmost-mcp", version, about = "MCP server for Docmost")]
struct Cli {
    /// Transport mode: stdio (opencode local) or http (Streamable HTTP + SSE)
    #[arg(long, short = 'm', default_value = "stdio")]
    mode: String,
}

#[tokio::main]
async fn main() -> Result<(), String> {
    tracing_subscriber::fmt().with_max_level(tracing::Level::INFO).init();

    let cli = Cli::parse();
    let cfg = config::Config::from_env()?;

    match cli.mode.as_str() {
        "stdio" => server::run_stdio(cfg).await,
        "http" => server::run_http(cfg).await,
        other => Err(format!("unknown mode: {other}")),
    }
}
