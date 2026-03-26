use clap::Parser;
use futures::StreamExt; // Required for .select_next_some()
use std::error::Error;
use tokio::select;

mod behaviour;
mod cli;
mod file_manager;

#[derive(Parser, Debug)]
#[command(author, version, about = "BitTorrent Lite - Decentralized P2P File Sharing")]
struct Args {
    #[arg(short, long, default_value_t = 0)]
    port: u16,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    tracing_subscriber::fmt::init();

    let args = Args::parse();

    println!("🚀 Starting BitTorrent Lite...");
    let mut swarm = behaviour::build_swarm(args.port).await?;

    println!("✅ Peer ID: {}", swarm.local_peer_id());
    println!("📁 Shared folder: ./shared (create it if not exists)");

    // Ensure shared folder exists
    if !std::path::Path::new("shared").exists() {
        std::fs::create_dir("shared").ok();
    }

    // CLI in background
    let mut cli_receiver = cli::start_cli();

    loop {
        select! {
            event = swarm.select_next_some() => {
                behaviour::handle_event(&mut swarm, event).await;
            }
            cmd = cli_receiver.recv() => {  // Changed from recv_async() to recv()
                if let Some(command) = cmd {
                    cli::handle_command(&mut swarm, command).await;
                }
            }
        }
    }
}