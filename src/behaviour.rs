use libp2p::{
    identify,
    mdns,
    noise,
    request_response,
    swarm::{NetworkBehaviour, Swarm, SwarmEvent},
    tcp,
    yamux,
    Multiaddr,
    PeerId,
    SwarmBuilder,
    StreamProtocol,
};
use std::error::Error;

// ====================== Request/Response Messages ======================
// ADDED `Clone` so the json codec can serialize/deserialize these.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum FileRequest {
    ListFiles,
    GetFile(String),                    // filename
    GetChunk(String, u64, u64),         // filename, offset, length
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum FileResponse {
    FileList(Vec<String>),
    Chunk(String,Vec<u8>),
    Error(String),
}

pub type FileRequestResponseBehaviour =
    request_response::json::Behaviour<FileRequest, FileResponse>;

// ====================== Custom NetworkBehaviour ======================
#[derive(NetworkBehaviour)]
// By removing #[behaviour(to_swarm = ...)], libp2p generates `BittorrentBehaviourEvent` automatically.
pub struct BittorrentBehaviour {
    pub mdns: mdns::tokio::Behaviour,
    pub identify: libp2p::identify::Behaviour,
    pub req_resp: FileRequestResponseBehaviour,
}

// ====================== Build Swarm ======================
pub async fn build_swarm(port: u16) -> Result<Swarm<BittorrentBehaviour>, Box<dyn Error>> {
    let keypair = libp2p::identity::Keypair::generate_ed25519();
    let peer_id = PeerId::from(keypair.public());

    // mDNS
    let mdns = mdns::tokio::Behaviour::new(mdns::Config::default(), peer_id)?;

    // Identify
    let identify = libp2p::identify::Behaviour::new(
        libp2p::identify::Config::new(
            "/bittorrent-lite/1.0.0".into(),
            keypair.public(),
        )
    );

    // Request-Response with JSON codec
    let req_resp = FileRequestResponseBehaviour::new(
        [(StreamProtocol::new("/bittorrent-lite/file/1"), request_response::ProtocolSupport::Full)],
        request_response::Config::default(),
    );

    let behaviour = BittorrentBehaviour {
        mdns,
        identify,
        req_resp,
    };

    let mut swarm = SwarmBuilder::with_existing_identity(keypair)
        .with_tokio()
        .with_tcp(
            tcp::Config::default(),
            noise::Config::new,
            yamux::Config::default,
        )?
        .with_behaviour(|_| behaviour)?
        .with_swarm_config(|cfg| {
            cfg.with_idle_connection_timeout(std::time::Duration::from_secs(60))
        })
        .build();

    // Listen on random port if 0
    let addr: Multiaddr = format!("/ip4/0.0.0.0/tcp/{}", if port == 0 { 0 } else { port }).parse()?;
    swarm.listen_on(addr)?;

    Ok(swarm)
}

// ====================== Handle Swarm Events ======================
pub async fn handle_event(
    swarm: &mut Swarm<BittorrentBehaviour>,
    event: SwarmEvent<BittorrentBehaviourEvent>, // Using the auto-generated event
) {
    match event {
        SwarmEvent::NewListenAddr { address, .. } => {
            println!("📡 Listening on {}", address);
        }

        SwarmEvent::Behaviour(BittorrentBehaviourEvent::Mdns(mdns::Event::Discovered(list))) => {
            for (peer_id, multiaddr) in list {
                println!("🔍 Discovered peer: {} at {}", peer_id, multiaddr);
                // Add address so we can talk to it
                swarm.behaviour_mut().req_resp.add_address(&peer_id, multiaddr.clone());
            }
        }

        SwarmEvent::Behaviour(BittorrentBehaviourEvent::Mdns(mdns::Event::Expired(list))) => {
            for (peer_id, _) in list {
                println!("⏰ Peer expired: {}", peer_id);
            }
        }

        SwarmEvent::Behaviour(BittorrentBehaviourEvent::Identify(_event)) => {
            // Un-comment to log: println!("Identify event: {:?}", _event);
        }

        SwarmEvent::Behaviour(BittorrentBehaviourEvent::ReqResp(event)) => {
            // Forward RequestResponse events to our file_manager
            crate::file_manager::handle_request_response(swarm, event).await;
        }

        SwarmEvent::ConnectionEstablished { peer_id, .. } => {
            println!("✅ Connected to peer: {}", peer_id);
        }

        SwarmEvent::ConnectionClosed { peer_id, .. } => {
            println!("❌ Connection closed with: {}", peer_id);
        }

        _ => {} // ignore other events
    }
}