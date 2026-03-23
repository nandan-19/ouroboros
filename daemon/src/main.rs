use std::sync::{Arc, RwLock};
use std::{error::Error, path::Path};

use orb_core::ipc_types::{
    DaemonState, DaemonStatePayload, IpcRequest, IpcResponse, PeerInfo, ResponseData,
};
use tokio::fs;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{UnixListener, UnixStream};
const SOCKET_PATH: &str = "/tmp/ourobors.sock";

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    println!("Starting Ouroboros Daemon");

    if Path::new(SOCKET_PATH).exists() {
        fs::remove_file(SOCKET_PATH).await?;
    }
    let listener = UnixListener::bind(SOCKET_PATH)?;

    println!("Listening for CLI commands in {}", SOCKET_PATH);

    loop {
        match listener.accept().await {
            Ok((stream, _addr)) => {
                tokio::spawn(async move {
                    if let Err(e) = handle_cli_commands(stream).await {
                        eprintln!("Error handling cli commands: {}", e);
                    }
                });
            }
            Err(e) => {
                eprintln!("Failed to accept IPC connection: {}", e);
            }
        }
    }
}

async fn handle_cli_commands(mut stream: UnixStream) -> Result<(), Box<dyn Error>> {
    let (reader, mut writer) = stream.split();

    let mut read_buff = BufReader::new(reader);
    let mut buffer = String::new();

    let bytes_read = read_buff.read_line(&mut buffer).await?;

    if bytes_read == 0 {
        return Ok(());
    }

    match serde_json::from_str::<IpcRequest>(&buffer) {
        Ok(request) => {
            println!("Received request from CLI: {:?}", request);

            let respone = match request {
                IpcRequest::Status => {
                    let mock_status = DaemonStatePayload {
                        state: DaemonState::Idle,
                        engaged_peer: None,
                        sync_folder: None,
                    };

                    IpcResponse::Success {
                        data: Some(ResponseData::DaemonStatus(mock_status)),
                    }
                }
                IpcRequest::Connect { target_id } => IpcResponse::Success { data: None },
                IpcRequest::GetPendingRequests => {
                    let peer = PeerInfo {
                        node_id: "1DT23".into(),
                        name: "Nandan".into(),
                    };
                    IpcResponse::Success {
                        data: Some(ResponseData::PendingList(peer)),
                    }
                }
                _ => IpcResponse::Error {
                    message: "Command not fully implemented!, wait for v2".into(),
                },
            };

            let mut respone_json = serde_json::to_string(&respone)?;
            respone_json.push('\n');
            writer.write_all(respone_json.as_bytes()).await?;
        }
        Err(e) => {
            let error_res = IpcResponse::Error {
                message: format!("Invalid JSON payload: {}", e),
            };
            let mut res_json = serde_json::to_string(&error_res)?;
            res_json.push('\n');
            writer.write_all(res_json.as_bytes()).await?;
        }
    }

    Ok(())
}
