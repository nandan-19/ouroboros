use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "actions", content = "payload")]
pub enum IpcRequest {
    Status,
    Connect { target_id: String },
    GetPendingRequests,
    AcceptPairing { peer_id: String, folder: PathBuf },
    RejectPairing { peer_id: String },
    SetFolder { folder_path: PathBuf },
    Breakup,
}
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PeerInfo {
    pub node_id: String,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum DaemonState {
    Idle,
    SeekingPair,
    Syncing,
    Offline,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DaemonStatePayload {
    pub state: DaemonState,
    pub engaged_peer: Option<PeerInfo>,
    pub sync_folder: Option<PathBuf>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ResponseData {
    DaemonStatus(DaemonStatePayload),
    PeerList(Vec<PeerInfo>),
    PendingList(PeerInfo),
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "status")]
#[serde(rename_all = "lowercase")]
pub enum IpcResponse {
    Success {
        #[serde(skip_serializing_if = "Option::is_none")]
        data: Option<ResponseData>,
    },
    Error {
        message: String,
    },
}
