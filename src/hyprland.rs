use serde::Deserialize;
use std::{
    env,
    io::{Read, Write},
    os::unix::net::UnixStream,
    path::PathBuf,
};

#[derive(Debug, Clone, Deserialize)]
pub struct Workspace {
    pub id: i32,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ActiveWorkspace {
    pub id: i32,
    pub name: String,
}

fn socket_path(socket: &str) -> Option<PathBuf> {
    let signature = env::var("HYPRLAND_INSTANCE_SIGNATURE").ok()?;

    Some(
        PathBuf::from("/tmp/hypr")
            .join(signature)
            .join(socket),
    )
}

fn request(socket: &str, message: &str) -> Result<String, String> {
    let path = socket_path(socket)
        .ok_or("Hyprland instance not found")?;

    let mut stream = UnixStream::connect(path)
        .map_err(|e| e.to_string())?;

    stream
        .write_all(message.as_bytes())
        .map_err(|e| e.to_string())?;

    let _ = stream.shutdown(std::net::Shutdown::Write);

    let mut response = String::new();

    stream
        .read_to_string(&mut response)
        .map_err(|e| e.to_string())?;

    Ok(response)
}

pub fn get_workspaces() -> Result<Vec<Workspace>, String> {
    let response = request(".socket.sock", "j/workspaces")?;

    serde_json::from_str(&response)
        .map_err(|e| e.to_string())
}

pub fn get_active_workspace() -> Result<ActiveWorkspace, String> {
    let response = request(".socket.sock", "j/activeworkspace")?;

    serde_json::from_str(&response)
        .map_err(|e| e.to_string())
}

pub fn switch_workspace(id: i32) -> Result<(), String> {
    if id <= 0 {
        return Err("Invalid workspace ID".into());
    }

    request(
        ".socket.sock",
        &format!("dispatch workspace {id}"),
    )?;

    Ok(())
}
