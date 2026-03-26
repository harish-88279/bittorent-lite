use super::behaviour::{FileRequest, FileResponse};
use libp2p::request_response;
use libp2p::Swarm;
use sha2::{Digest, Sha256};
use std::path::Path;
use tokio::fs::File;
use tokio::io::{AsyncReadExt, AsyncSeekExt, SeekFrom};

const CHUNK_SIZE: usize = 256 * 1024; // 256 KB

pub fn get_shared_files() -> Vec<String> {
    std::fs::read_dir("shared")
        .map(|entries| {
            entries
                .filter_map(|e| e.ok())
                .filter(|e| e.file_type().map(|t| t.is_file()).unwrap_or(false))
                .filter_map(|e| e.file_name().into_string().ok())
                .collect()
        })
        .unwrap_or_default()
}

pub fn calculate_checksum(path: &str) -> String {
    let mut file = std::fs::File::open(format!("shared/{}", path)).unwrap();
    let mut hasher = Sha256::new();
    std::io::copy(&mut file, &mut hasher).unwrap();
    format!("{:x}", hasher.finalize())
}

pub async fn handle_request_response(
    swarm: &mut Swarm<super::behaviour::BittorrentBehaviour>,
    event: request_response::Event<FileRequest, FileResponse>,
) {
    match event {
        request_response::Event::Message { message, .. } => match message {
            request_response::Message::Request { request, channel, .. } => {
                match request {
                    FileRequest::ListFiles => {
                        let files = get_shared_files();
                        let _ = swarm.behaviour_mut().req_resp.send_response(channel, FileResponse::FileList(files));
                    }
                    FileRequest::GetChunk(filename, offset, length) => {
                        let path = format!("shared/{}", filename);
                        if Path::new(&path).exists() {
                            // Cast length to usize for the read_chunk function
                            let data = read_chunk(&path, offset, length as usize).await;
                            let _ = swarm.behaviour_mut().req_resp.send_response(channel, FileResponse::Chunk(data));
                        } else {
                            let _ = swarm.behaviour_mut().req_resp.send_response(channel, FileResponse::Error("File not found".into()));
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        },
        _ => {}
    }
}

async fn read_chunk(path: &str, offset: u64, length: usize) -> Vec<u8> {
    let mut file = File::open(path).await.unwrap();
    file.seek(SeekFrom::Start(offset)).await.unwrap();
    let mut buf = vec![0u8; length];
    let _ = file.read_exact(&mut buf).await;
    buf
}