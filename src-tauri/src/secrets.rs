use keyring::Entry;

const SERVICE: &str = "REcord";
const BOT_TOKEN_USER: &str = "discord-bot-token";

fn entry() -> Result<Entry, String> { Entry::new(SERVICE, BOT_TOKEN_USER).map_err(|error| error.to_string()) }

pub(crate) fn read_bot_token() -> Result<String, String> { entry()?.get_password().map_err(|error| error.to_string()) }

#[tauri::command]
pub fn save_bot_token(token: String) -> Result<(), String> {
    if token.trim().is_empty() { return Err("Bot token cannot be empty".to_string()); }
    entry()?.set_password(token.trim()).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn has_bot_token() -> Result<bool, String> {
    match entry()?.get_password() { Ok(token) => Ok(!token.is_empty()), Err(keyring::Error::NoEntry) => Ok(false), Err(error) => Err(error.to_string()) }
}

#[tauri::command]
pub fn delete_bot_token() -> Result<(), String> {
    match entry()?.delete_credential() { Ok(()) | Err(keyring::Error::NoEntry) => Ok(()), Err(error) => Err(error.to_string()) }
}
