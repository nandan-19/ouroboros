use clap::{Parser, Subcommand};
use orb_core::ipc_types::{IpcRequest, IpcResponse, ResponseData};
use serde_json;
use std::{error, path::PathBuf};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::UnixStream,
};
const SOCKET_PATH: &str = "/tmp/ourobors.sock";

#[derive(Parser)]
#[command(name = "orb", about = "Ouroboros CLI - Local first P2P sync")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Status,
    Connect {
        #[arg(short, long)]
        target_id: String,
    },
    Accept {
        #[arg(short, long)]
        peer_id: String,

        #[arg(short, long)]
        folder: PathBuf,
    },
    GetPendingDetails,
    Reject {
        #[arg(short, long)]
        peer_id: String,
    },
    Folder {
        #[arg(short, long)]
        folder: PathBuf,
    },
    Breakup,
}
#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    let request = match cli.command {
        Commands::Status => IpcRequest::Status,
        Commands::Connect { target_id } => IpcRequest::Connect { target_id },
        Commands::Accept { peer_id, folder } => IpcRequest::AcceptPairing { peer_id, folder },
        Commands::Reject { peer_id } => IpcRequest::RejectPairing { peer_id },
        Commands::Folder { folder } => IpcRequest::SetFolder {
            folder_path: folder,
        },
        Commands::GetPendingDetails => IpcRequest::GetPendingRequests,
        Commands::Breakup => IpcRequest::Breakup,
    };

    if let Err(e) = send_ipc_request(request).await {
        eprintln!("Fatal error communicating with daemon: {}", e);
        eprintln!("Is the Ouroboros daemon (orbd) running?");
    }
}

async fn send_ipc_request(request: IpcRequest) -> Result<(), Box<dyn error::Error>> {
    let mut stream = UnixStream::connect(SOCKET_PATH).await?;

    let mut json_payload = serde_json::to_string(&request)?;
    json_payload.push('\n');
    stream.write_all(json_payload.as_bytes()).await?;

    let mut buffer = String::new();
    stream.read_to_string(&mut buffer).await?;

    if let Ok(response) = serde_json::from_str::<IpcResponse>(&buffer) {
        match response {
            IpcResponse::Success { data } => {
                println!("Success!");
                if let Some(payload) = data {
                    match payload {
                        ResponseData::DaemonStatus(status) => {
                            println!("State {:?}", status.state);
                            if let Some(peer) = status.engaged_peer {
                                println!("Engaged peer {} ({})", peer.node_id, peer.name);
                            }
                            if let Some(syncfolder) = status.sync_folder {
                                println!("Synced folder {:?}", syncfolder);
                            }
                        }
                        ResponseData::PeerList(peers) => {
                            println!("NearBy peers are");
                            for peer in peers {
                                println!("{} ({})", peer.node_id, peer.name);
                            }
                        }
                        ResponseData::PendingList(peer) => {
                            println!("Request by: {} {}", peer.node_id, peer.name);
                        }
                    }
                }
            }
            IpcResponse::Error { message } => {
                eprintln!("Daemon Error: {}", message);
            }
        }
    } else {
        eprintln!("Received malformed data from Daemon: ");
    }

    Ok(())
}
