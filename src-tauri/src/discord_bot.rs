use futures_util::{SinkExt, StreamExt};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use tokio_tungstenite::{connect_async, tungstenite::Message as WsMessage};

use crate::secrets;

const API_BASE: &str = "https://discord.com/api/v10";
const GATEWAY_URL: &str = "wss://gateway.discord.gg/?v=10&encoding=json";

#[derive(Debug, Serialize)]
pub struct DiscordServer { pub id: String, pub name: String, pub icon: Option<String> }

#[derive(Debug, Serialize)]
pub struct DiscordChannel { pub id: String, pub name: String, pub kind: u8, pub parent_id: Option<String> }

#[derive(Debug, Serialize)]
pub struct DiscordMessage { pub id: String, pub channel_id: String, pub author: String, pub body: String, pub timestamp: String }

#[derive(Debug, Deserialize)]
struct ApiServer { id: String, name: String, icon: Option<String> }

#[derive(Debug, Deserialize)]
struct ApiChannel { id: String, name: String, #[serde(rename = "type")] kind: u8, parent_id: Option<String> }

#[derive(Debug, Deserialize)]
struct ApiUser { username: String }

#[derive(Debug, Deserialize)]
struct ApiMessage { id: String, channel_id: String, author: ApiUser, content: String, timestamp: String }

#[derive(Debug, Serialize)]
struct SendMessage<'a> { content: &'a str }

fn client() -> Result<(Client, String), String> { Ok((Client::new(), secrets::read_bot_token()?)) }

async fn get<T: for<'de> Deserialize<'de>>(path: &str) -> Result<T, String> {
    let (client, token) = client()?;
    let response = client.get(format!("{API_BASE}{path}")).header("Authorization", format!("Bot {token}")).send().await.map_err(|error| error.to_string())?;
    if !response.status().is_success() { return Err(format!("Discord REST request failed with HTTP {}", response.status())); }
    response.json().await.map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn discord_list_servers() -> Result<Vec<DiscordServer>, String> {
    Ok(get::<Vec<ApiServer>>("/users/@me/guilds").await?.into_iter().map(|item| DiscordServer { id: item.id, name: item.name, icon: item.icon }).collect())
}

#[tauri::command]
pub async fn discord_list_channels(server_id: String) -> Result<Vec<DiscordChannel>, String> {
    Ok(get::<Vec<ApiChannel>>(&format!("/guilds/{server_id}/channels")).await?.into_iter().map(|item| DiscordChannel { id: item.id, name: item.name, kind: item.kind, parent_id: item.parent_id }).collect())
}

#[tauri::command]
pub async fn discord_list_messages(channel_id: String, limit: Option<u8>) -> Result<Vec<DiscordMessage>, String> {
    let amount = limit.unwrap_or(50).clamp(1, 100);
    Ok(get::<Vec<ApiMessage>>(&format!("/channels/{channel_id}/messages?limit={amount}")).await?.into_iter().map(|item| DiscordMessage { id: item.id, channel_id: item.channel_id, author: item.author.username, body: item.content, timestamp: item.timestamp }).collect())
}

#[tauri::command]
pub async fn discord_send_message(channel_id: String, content: String) -> Result<DiscordMessage, String> {
    let (client, token) = client()?;
    let response = client.post(format!("{API_BASE}/channels/{channel_id}/messages")).header("Authorization", format!("Bot {token}")).json(&SendMessage { content: &content }).send().await.map_err(|error| error.to_string())?;
    if !response.status().is_success() { return Err(format!("Discord REST request failed with HTTP {}", response.status())); }
    let item = response.json::<ApiMessage>().await.map_err(|error| error.to_string())?;
    Ok(DiscordMessage { id: item.id, channel_id: item.channel_id, author: item.author.username, body: item.content, timestamp: item.timestamp })
}

#[tauri::command]
pub async fn discord_gateway_connect() -> Result<String, String> {
    let token = secrets::read_bot_token()?;
    let (mut socket, _) = connect_async(GATEWAY_URL).await.map_err(|error| error.to_string())?;
    let hello = socket.next().await.ok_or_else(|| "Gateway closed before Hello".to_string())?.map_err(|error| error.to_string())?;
    if !matches!(hello, WsMessage::Text(_)) { return Err("Gateway returned an invalid Hello payload".to_string()); }
    let identify = serde_json::json!({ "op": 2, "d": { "token": token, "intents": 513, "properties": { "os": "windows", "browser": "record", "device": "record" } } });
    socket.send(WsMessage::Text(identify.to_string().into())).await.map_err(|error| error.to_string())?;
    Ok("Gateway Identify sent".to_string())
}
