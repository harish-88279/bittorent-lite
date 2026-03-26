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

// Notice the underscore is removed from `swarm`!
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
        // NEW: Ask a peer what files they have
        "ask" if parts.len() == 2 => {
            if let Ok(peer_id) = PeerId::from_str(parts[1]) {
                println!("🔍 Asking {} for their file list...", peer_id);
                swarm.behaviour_mut().req_resp.send_request(&peer_id, super::behaviour::FileRequest::ListFiles);
            }
        }
        "download" if parts.len() >= 3 => {
            if let Ok(peer_id) = PeerId::from_str(parts[1]) {
                let filename = parts[2].to_string();
                println!("⬇️  Requesting {} from {}", filename, peer_id);
                
                // Requesting up to 10MB as a single chunk for simplicity in this Lite version
                let req = super::behaviour::FileRequest::GetChunk(filename, 0, 10 * 1024 * 1024);
                swarm.behaviour_mut().req_resp.send_request(&peer_id, req);
            } else {
                println!("❌ Invalid Peer ID. Make sure you copy it exactly.");
            }
        }
        "help" => {
            println!("Commands:");
            println!("  list                         - Show local shared files");
            println!("  ask <peer_id>                - See what files another peer has");
            println!("  download <peer_id> <file>    - Download a file from a peer");
            println!("  help                         - Show this help");
        }
        _ => println!("Unknown command. Type 'help'"),
    }
}