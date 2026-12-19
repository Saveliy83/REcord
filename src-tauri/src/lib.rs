mod discord_bot;
mod oauth;
mod secrets;
mod storage;

use storage::CacheStore;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(CacheStore::default())
        .setup(|app| {
            storage::initialize_storage(app.handle()).map_err(std::io::Error::other)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            storage::init_storage,
            storage::cache_message,
            storage::cached_messages,
            storage::clear_cache,
            oauth::oauth_start,
            oauth::oauth_exchange_code,
            oauth::oauth_session,
            oauth::oauth_logout,
            secrets::save_bot_token,
            secrets::has_bot_token,
            secrets::delete_bot_token,
            discord_bot::discord_list_servers,
            discord_bot::discord_list_channels,
            discord_bot::discord_create_channel,
            discord_bot::discord_update_channel,
            discord_bot::discord_delete_channel,
            discord_bot::discord_get_server_settings,
            discord_bot::discord_update_server_settings,
            discord_bot::discord_list_messages,
            discord_bot::discord_list_members,
            discord_bot::discord_list_roles,
            discord_bot::discord_update_role,
            discord_bot::discord_send_message,
            discord_bot::discord_edit_message,
            discord_bot::discord_delete_message,
            discord_bot::discord_pin_message,
            discord_bot::discord_gateway_connect
        ])
        .run(tauri::generate_context!())
        .expect("error while running REcord");
}
