use tokio::sync::mpsc;
use libp2p::PeerId;
use std::str::FromStr;

pub fn start_cli() -> mpsc::Receiver<String> {
    let (tx, rx) = mpsc::channel(32);
    tokio::spawn(async move {
        loop {
            let mut input = String::new();
            if std::io::stdin().read_line(&mut input).is_ok() {
                let _ = tx.send(input.trim().to_string()).await;
            }
        }
    });
    rx
}

pub async fn handle_command(swarm: &mut libp2p::Swarm<super::behaviour::BittorrentBehaviour>, cmd: String) {
    let parts: Vec<&str> = cmd.split_whitespace().collect();
    if parts.is_empty() { return; }

    match parts[0] {
        "list" => {
            println!("📋 Shared files on this peer: {:?}", super::file_manager::get_shared_files());
        }
        "peers" => {
            println!("👥 Connected peers: (check discovery logs)");
        }
        "download" if parts.len() >= 3 => {
            if let Ok(peer_id) = PeerId::from_str(parts[1]) {
                let filename = parts[2];
                println!("⬇️  Requesting {} from {}", filename, peer_id);
                // TODO: Send FileRequest::GetChunk or ListFiles first
            }
        }
        "help" => {
            println!("Commands:");
            println!("  list              - Show local shared files");
            println!("  peers             - Show discovered peers");
            println!("  download <peer_id> <filename>  - Start download");
            println!("  help              - Show this help");
        }
        _ => println!("Unknown command. Type 'help'"),
    }
}