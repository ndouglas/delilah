use clap::Parser;

#[derive(Parser)]
#[command(name = "delilah", about = "Personal library manager and reading advisor")]
struct Cli {
    #[command(subcommand)]
    command: Option<delilah::cli::Command>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    println!("delilah v{}", env!("CARGO_PKG_VERSION"));
    Ok(())
}
