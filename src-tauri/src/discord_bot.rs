use futures_util::{SinkExt, StreamExt};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};
use std::time::Duration;
use tokio::sync::Mutex;
use tokio_tungstenite::{connect_async, tungstenite::Message as WsMessage};
use tauri::{AppHandle, Emitter};

use crate::secrets;

const API_BASE: &str = "https://discord.com/api/v10";
const GATEWAY_URL: &str = "wss://gateway.discord.gg/?v=10&encoding=json";
const USER_AGENT: &str = "REcord/0.1 (+https://github.com/Saveliy83/REcord)";

#[derive(Debug, Serialize)]
pub struct DiscordServer { pub id: String, pub name: String, pub icon: Option<String> }

#[derive(Debug, Serialize)]
pub struct DiscordChannel { pub id: String, pub name: String, pub kind: u8, pub parent_id: Option<String>, pub position: i32 }
#[derive(Debug, Serialize)]
pub struct DiscordServerSettings { pub id: String, pub name: String, pub description: Option<String>, pub icon: Option<String>, pub verification_level: u8, pub default_message_notifications: u8 }

#[derive(Debug, Serialize)]
pub struct DiscordMessage { pub id: String, pub channel_id: String, pub author: String, pub body: String, pub timestamp: String }
#[derive(Debug, Serialize)]
pub struct DiscordMember { pub id: String, pub name: String, pub online: bool, pub status: String }
#[derive(Debug, Serialize)]
pub struct DiscordRole { pub id: String, pub name: String, pub color: u32, pub position: i32, pub permissions: String, pub managed: bool }

#[derive(Debug, Deserialize)]
struct ApiServer { id: String, name: String, icon: Option<String> }
#[derive(Debug, Deserialize)]
struct ApiServerSettings { id: String, name: String, description: Option<String>, icon: Option<String>, verification_level: u8, default_message_notifications: u8 }

#[derive(Debug, Deserialize)]
struct ApiChannel { id: String, name: String, #[serde(rename = "type")] kind: u8, parent_id: Option<String>, position: i32 }

fn channel_from_api(item: ApiChannel) -> DiscordChannel { DiscordChannel { id: item.id, name: item.name, kind: item.kind, parent_id: item.parent_id, position: item.position } }

#[derive(Debug, Deserialize)]
struct ApiUser { id: String, username: String }

#[derive(Debug, Deserialize)]
struct ApiMessage { id: String, channel_id: String, author: ApiUser, content: String, timestamp: String }
#[derive(Debug, Deserialize)]
struct ApiMember { user: Option<ApiUser>, nick: Option<String> }
#[derive(Debug, Deserialize)]
struct ApiRole { id: String, name: String, color: u32, position: i32, permissions: String, managed: bool }

#[derive(Debug, Deserialize)]
struct GatewayHello { op: u8, d: GatewayHelloData }

#[derive(Debug, Deserialize)]
struct GatewayHelloData { heartbeat_interval: u64 }

#[derive(Debug, Deserialize)]
struct RateLimitBody { retry_after: Option<f64>, global: Option<bool> }

#[derive(Clone, Default)]
struct RateLimitManager { routes: Arc<Mutex<HashMap<String, tokio::time::Instant>>> }

impl RateLimitManager {
    async fn wait(&self, route: &str) {
        let until = self.routes.lock().await.get(route).copied();
        if let Some(until) = until {
            let now = tokio::time::Instant::now();
            if until > now { tokio::time::sleep(until - now).await; }
        }
    }
    async fn delay(&self, route: &str, seconds: f64) {
        self.routes.lock().await.insert(route.to_string(), tokio::time::Instant::now() + Duration::from_secs_f64(seconds.max(0.0)));
    }

    async fn apply_headers(&self, route: &str, headers: &reqwest::header::HeaderMap) {
        let remaining = headers.get("x-ratelimit-remaining").and_then(|value| value.to_str().ok());
        if remaining != Some("0") { return; }
        let seconds = headers.get("x-ratelimit-reset-after")
            .or_else(|| headers.get("retry-after"))
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.parse::<f64>().ok());
        if let Some(seconds) = seconds { self.delay(route, seconds).await; }
    }
}

static RATE_LIMITS: OnceLock<RateLimitManager> = OnceLock::new();

fn rate_limits() -> &'static RateLimitManager {
    RATE_LIMITS.get_or_init(RateLimitManager::default)
}

#[derive(Debug, Serialize)]
struct SendMessage<'a> { content: &'a str }

fn client() -> Result<(Client, String), String> {
    let client = Client::builder().user_agent(USER_AGENT).build().map_err(|error| error.to_string())?;
    let token = secrets::read_bot_token()?;
    if token.trim().is_empty() || token.to_ascii_lowercase().starts_with("bot ") {
        return Err("Некорректный bot token. Сохраните значение без префикса Bot".to_string());
    }
    Ok((client, token))
}

async fn request<T: for<'de> Deserialize<'de>>(method: reqwest::Method, path: &str, body: Option<serde_json::Value>) -> Result<T, String> {
    let (client, token) = client()?;
    let manager = rate_limits();
    manager.wait("__global__").await;
    manager.wait(path).await;
    let send = |method: reqwest::Method, body: Option<serde_json::Value>| async {
        let mut request = client.request(method, format!("{API_BASE}{path}")).header("Authorization", format!("Bot {token}"));
        if let Some(body) = body { request = request.json(&body); }
        request.send().await
    };
    let mut response = send(method.clone(), body.clone()).await.map_err(|error| error.to_string())?;
    manager.apply_headers(path, response.headers()).await;
    if response.status().as_u16() == 429 {
        let fallback = response.headers().get("retry-after").and_then(|value| value.to_str().ok()).and_then(|value| value.parse::<f64>().ok()).unwrap_or(1.0);
        let header_global = response.headers().get("x-ratelimit-global").and_then(|value| value.to_str().ok()).map(|value| value == "true").unwrap_or(false);
        let payload = response.json::<RateLimitBody>().await.unwrap_or(RateLimitBody { retry_after: None, global: None });
        let seconds = payload.retry_after.unwrap_or(fallback);
        let key = if payload.global.unwrap_or(header_global) { "__global__" } else { path };
        manager.delay(key, seconds).await;
        tokio::time::sleep(Duration::from_secs_f64(seconds.max(0.0))).await;
        if key == "__global__" {
            manager.wait("__global__").await;
        } else {
            manager.wait(path).await;
        }
        response = send(method, body).await.map_err(|error| error.to_string())?;
    }
    if !response.status().is_success() { return Err(format!("Discord REST request failed with HTTP {}", response.status())); }
    response.json().await.map_err(|error| error.to_string())
}

async fn get<T: for<'de> Deserialize<'de>>(path: &str) -> Result<T, String> {
    request(reqwest::Method::GET, path, None).await
}

#[tauri::command]
pub async fn discord_list_servers() -> Result<Vec<DiscordServer>, String> {
    Ok(get::<Vec<ApiServer>>("/users/@me/guilds").await?.into_iter().map(|item| DiscordServer { id: item.id, name: item.name, icon: item.icon }).collect())
}

#[tauri::command]
pub async fn discord_list_channels(server_id: String) -> Result<Vec<DiscordChannel>, String> {
    let mut channels = get::<Vec<ApiChannel>>(&format!("/guilds/{server_id}/channels")).await?.into_iter().map(channel_from_api).collect::<Vec<_>>();
    channels.sort_by_key(|channel| (channel.parent_id.is_some(), channel.position));
    Ok(channels)
}

#[tauri::command]
pub async fn discord_create_channel(server_id: String, name: String, kind: u8, parent_id: Option<String>, topic: Option<String>, rate_limit_per_user: Option<u16>) -> Result<DiscordChannel, String> {
    let name = name.trim();
    if name.is_empty() || name.len() > 100 { return Err("Channel name must contain between 1 and 100 characters".to_string()); }
    let channel = request::<ApiChannel>(reqwest::Method::POST, &format!("/guilds/{server_id}/channels"), Some(serde_json::json!({"name": name, "type": kind, "parent_id": parent_id, "topic": topic, "rate_limit_per_user": rate_limit_per_user}))).await?;
    Ok(channel_from_api(channel))
}

#[tauri::command]
pub async fn discord_update_channel(channel_id: String, name: Option<String>, kind: Option<u8>, parent_id: Option<String>, position: Option<i32>, topic: Option<String>, rate_limit_per_user: Option<u16>) -> Result<DiscordChannel, String> {
    let channel = request::<ApiChannel>(reqwest::Method::PATCH, &format!("/channels/{channel_id}"), Some(serde_json::json!({"name": name, "type": kind, "parent_id": parent_id, "position": position, "topic": topic, "rate_limit_per_user": rate_limit_per_user}))).await?;
    Ok(channel_from_api(channel))
}

#[tauri::command]
pub async fn discord_delete_channel(channel_id: String) -> Result<(), String> {
    request::<serde_json::Value>(reqwest::Method::DELETE, &format!("/channels/{channel_id}"), None).await?;
    Ok(())
}

#[tauri::command]
pub async fn discord_get_server_settings(server_id: String) -> Result<DiscordServerSettings, String> {
    let server = get::<ApiServerSettings>(&format!("/guilds/{server_id}")).await?;
    Ok(DiscordServerSettings { id: server.id, name: server.name, description: server.description, icon: server.icon, verification_level: server.verification_level, default_message_notifications: server.default_message_notifications })
}

#[tauri::command]
pub async fn discord_update_server_settings(server_id: String, name: Option<String>, description: Option<String>, verification_level: Option<u8>, default_message_notifications: Option<u8>) -> Result<DiscordServerSettings, String> {
    let server = request::<ApiServerSettings>(reqwest::Method::PATCH, &format!("/guilds/{server_id}"), Some(serde_json::json!({"name": name, "description": description, "verification_level": verification_level, "default_message_notifications": default_message_notifications}))).await?;
    Ok(DiscordServerSettings { id: server.id, name: server.name, description: server.description, icon: server.icon, verification_level: server.verification_level, default_message_notifications: server.default_message_notifications })
}

#[tauri::command]
pub async fn discord_list_messages(channel_id: String, limit: Option<u8>) -> Result<Vec<DiscordMessage>, String> {
    let amount = limit.unwrap_or(50).clamp(1, 100);
    Ok(get::<Vec<ApiMessage>>(&format!("/channels/{channel_id}/messages?limit={amount}")).await?.into_iter().map(|item| DiscordMessage { id: item.id, channel_id: item.channel_id, author: item.author.username, body: item.content, timestamp: item.timestamp }).collect())
}

#[tauri::command]
pub async fn discord_list_members(server_id: String, limit: Option<u16>) -> Result<Vec<DiscordMember>, String> {
    let amount = limit.unwrap_or(1000).clamp(1, 1000);
    let members = get::<Vec<ApiMember>>(&format!("/guilds/{server_id}/members?limit={amount}")).await?;
    Ok(members.into_iter().filter_map(|member| member.user.map(|user| DiscordMember { id: user.id, name: member.nick.unwrap_or(user.username), online: false, status: "offline".to_string() })).collect())
}

#[tauri::command]
pub async fn discord_list_roles(server_id: String) -> Result<Vec<DiscordRole>, String> {
    Ok(get::<Vec<ApiRole>>(&format!("/guilds/{server_id}/roles")).await?.into_iter().map(|role| DiscordRole { id: role.id, name: role.name, color: role.color, position: role.position, permissions: role.permissions, managed: role.managed }).collect())
}

#[tauri::command]
pub async fn discord_update_role(server_id: String, role_id: String, name: Option<String>, color: Option<u32>, permissions: Option<String>) -> Result<DiscordRole, String> {
    let body = serde_json::json!({ "name": name, "color": color, "permissions": permissions });
    let role = request::<ApiRole>(reqwest::Method::PATCH, &format!("/guilds/{server_id}/roles/{role_id}"), Some(body)).await?;
    Ok(DiscordRole { id: role.id, name: role.name, color: role.color, position: role.position, permissions: role.permissions, managed: role.managed })
}

#[tauri::command]
pub async fn discord_send_message(channel_id: String, content: String) -> Result<DiscordMessage, String> {
    let content = content.trim();
    if content.is_empty() || content.chars().count() > 2000 { return Err("Message must contain between 1 and 2000 characters".to_string()); }
    let item = request::<ApiMessage>(reqwest::Method::POST, &format!("/channels/{channel_id}/messages"), Some(serde_json::json!(SendMessage { content }))).await?;
    Ok(DiscordMessage { id: item.id, channel_id: item.channel_id, author: item.author.username, body: item.content, timestamp: item.timestamp })
}

#[tauri::command]
pub async fn discord_edit_message(channel_id: String, message_id: String, content: String) -> Result<DiscordMessage, String> {
    let content = content.trim();
    if content.is_empty() || content.chars().count() > 2000 { return Err("Message must contain between 1 and 2000 characters".to_string()); }
    let item = request::<ApiMessage>(reqwest::Method::PATCH, &format!("/channels/{channel_id}/messages/{message_id}"), Some(serde_json::json!({"content": content}))).await?;
    Ok(DiscordMessage { id: item.id, channel_id: item.channel_id, author: item.author.username, body: item.content, timestamp: item.timestamp })
}

#[tauri::command]
pub async fn discord_delete_message(channel_id: String, message_id: String) -> Result<(), String> {
    request::<serde_json::Value>(reqwest::Method::DELETE, &format!("/channels/{channel_id}/messages/{message_id}"), None).await?;
    Ok(())
}

#[tauri::command]
pub async fn discord_pin_message(channel_id: String, message_id: String, pinned: bool) -> Result<(), String> {
    let method = if pinned { reqwest::Method::PUT } else { reqwest::Method::DELETE };
    request::<serde_json::Value>(method, &format!("/channels/{channel_id}/pins/{message_id}"), None).await?;
    Ok(())
}

#[tauri::command]
pub async fn discord_gateway_connect(app: AppHandle) -> Result<String, String> {
    let token = secrets::read_bot_token()?;
    tauri::async_runtime::spawn(async move { gateway_loop(token, app).await; });
    Ok("Gateway reconnect loop started".to_string())
}

async fn gateway_loop(token: String, app: AppHandle) {
    let mut attempt: u32 = 0;
    loop {
        let result = gateway_session(&token, &app).await;
        match result {
            Ok(()) => {
                attempt = 0;
                println!("[discord-gateway] status=closed");
            }
            Err(status) => {
                println!("[discord-gateway] status={status}");
                if matches!(status.as_str(), "authentication_failed" | "disallowed_intents") {
                    break;
                }
            }
        }
        attempt = attempt.saturating_add(1);
        let delay = (2_u64.saturating_pow(attempt.min(5))).min(30);
        tokio::time::sleep(Duration::from_secs(delay)).await;
    }
}

async fn gateway_session(token: &str, app: &AppHandle) -> Result<(), String> {
    let (mut socket, _) = connect_async(GATEWAY_URL).await.map_err(|_| "connect_failed".to_string())?;
    let hello = socket.next().await.ok_or_else(|| "Gateway closed before Hello".to_string())?.map_err(|error| error.to_string())?;
    let hello = match hello { WsMessage::Text(payload) => serde_json::from_str::<GatewayHello>(&payload).map_err(|_| "Gateway Hello payload was invalid".to_string())?, _ => return Err("Gateway returned an invalid Hello payload".to_string()) };
    if hello.op != 10 || hello.d.heartbeat_interval == 0 { return Err("Gateway Hello did not provide a valid heartbeat interval".to_string()); }
    // GUILDS (1) + GUILD_MESSAGES (512) + MESSAGE_CONTENT (32768).
    // GUILDS + GUILD_MEMBERS + GUILD_PRESENCES + GUILD_MESSAGES + MESSAGE_CONTENT.
    let identify = serde_json::json!({ "op": 2, "d": { "token": token, "intents": 33539, "properties": { "os": "windows", "browser": "record", "device": "record" } } });
    socket.send(WsMessage::Text(identify.to_string().into())).await.map_err(|error| error.to_string())?;
    let interval = hello.d.heartbeat_interval;
    println!("[discord-gateway] status=identified");
    let mut heartbeat = tokio::time::interval(Duration::from_millis(interval));
    let mut sequence: Option<u64> = None;
    loop {
            tokio::select! {
                _ = heartbeat.tick() => {
                    if socket.send(WsMessage::Text(serde_json::json!({ "op": 1, "d": sequence }).to_string().into())).await.is_err() {
                        return Err("heartbeat_failed".to_string());
                    }
                    println!("[discord-gateway] status=heartbeat_sent");
                }
                message = socket.next() => {
                    match message {
                        Some(Ok(WsMessage::Text(payload))) => {
                            if let Ok(value) = serde_json::from_str::<serde_json::Value>(&payload) {
                                if let Some(next) = value.get("s").and_then(|value| value.as_u64()) {
                                    sequence = Some(next);
                                }
                                match value.get("op").and_then(|op| op.as_u64()) {
                                    Some(9) => return Err("invalid_session".to_string()),
                                    Some(11) => println!("[discord-gateway] status=heartbeat_ack"),
                                    Some(0) if value.get("t").and_then(|event| event.as_str()) == Some("PRESENCE_UPDATE") => {
                                        if let (Some(user_id), Some(status)) = (value.pointer("/d/user/id").and_then(|v| v.as_str()), value.pointer("/d/status").and_then(|v| v.as_str())) {
                                            let _ = app.emit("discord-presence-update", serde_json::json!({ "userId": user_id, "status": status, "online": status != "offline" }));
                                        }
                                    }
                                    _ => {}
                                }
                            }
                        }
                        Some(Ok(WsMessage::Close(frame))) => {
                            if let Some(frame) = frame {
                                return Err(match u16::from(frame.code) {
                                    4004 => "authentication_failed".to_string(),
                                    4014 => "disallowed_intents".to_string(),
                                    _ => "closed".to_string(),
                                });
                            }
                            return Err("closed".to_string());
                        }
                        Some(Err(_)) | None => {
                            return Err("closed".to_string());
                        }
                        _ => {}
                    }
                }
            }
        }
}
