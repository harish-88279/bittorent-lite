use super::behaviour::{FileRequest, FileResponse};
use libp2p::request_response;
use libp2p::Swarm;
use std::path::Path;
use tokio::fs::File;
use tokio::io::{AsyncReadExt, AsyncSeekExt, SeekFrom};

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

pub async fn handle_request_response(
    swarm: &mut Swarm<super::behaviour::BittorrentBehaviour>,
    event: request_response::Event<FileRequest, FileResponse>,
) {
    match event {
        request_response::Event::Message { message, .. } => match message {
            // 1. Handle incoming REQUESTS (Someone wants our file)
            request_response::Message::Request { request, channel, .. } => {
                match request {
                    FileRequest::ListFiles => {
                        let files = get_shared_files();
                        let _ = swarm.behaviour_mut().req_resp.send_response(channel, FileResponse::FileList(files));
                    }
                    FileRequest::GetChunk(filename, offset, length) => {
                        let path = format!("shared/{}", filename);
                        if Path::new(&path).exists() {
                            let data = read_chunk(&path, offset, length as usize).await;
                            // Send filename back with the chunk
                            let _ = swarm.behaviour_mut().req_resp.send_response(channel, FileResponse::Chunk(filename, data));
                        } else {
                            let _ = swarm.behaviour_mut().req_resp.send_response(channel, FileResponse::Error("File not found".into()));
                        }
                    }
                    // ADD THIS CATCH-ALL TO FIX THE ERROR
                    _ => {} 
                }
            }
            // 2. Handle incoming RESPONSES (We got the file we asked for!)
            request_response::Message::Response { response, .. } => {
                match response {
                    FileResponse::Chunk(filename, data) => {
                        println!("💾 Received file data for '{}' ({} bytes). Saving...", filename, data.len());
                        // Prefixing with "downloaded_" so it doesn't overwrite the original if testing locally
                        let save_path = format!("shared/downloaded_{}", filename);
                        std::fs::write(&save_path, data).unwrap();
                        println!("✅ File successfully saved to {}", save_path);
                    }
                    FileResponse::FileList(files) => {
                        println!("📋 Remote peer has files: {:?}", files);
                    }
                    FileResponse::Error(e) => println!("❌ Error from peer: {}", e),
                }
            }
        },
        _ => {}
    }
}

async fn read_chunk(path: &str, offset: u64, length: usize) -> Vec<u8> {
    let mut file = File::open(path).await.unwrap();
    file.seek(SeekFrom::Start(offset)).await.unwrap();
    let mut buf = vec![0u8; length];
    
    // Get the actual number of bytes read
    let n = file.read(&mut buf).await.unwrap_or(0);
    
    // Shrink the buffer so we don't send megabytes of empty zeroes!
    buf.truncate(n); 
    
    buf
}