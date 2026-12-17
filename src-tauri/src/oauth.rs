use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct OAuthExchangeRequest {
    pub client_id: String,
    pub code: String,
    pub code_verifier: String,
    pub redirect_uri: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OAuthTokenResponse {
    pub access_token: String,
    pub token_type: String,
    pub expires_in: u64,
    pub refresh_token: Option<String>,
    pub scope: String,
}

#[tauri::command]
pub async fn oauth_exchange_code(request: OAuthExchangeRequest) -> Result<OAuthTokenResponse, String> {
    if request.client_id.trim().is_empty() || request.code.trim().is_empty() || request.code_verifier.trim().is_empty() {
        return Err("OAuth request is incomplete".to_string());
    }
    let response = reqwest::Client::new()
        .post("https://discord.com/api/oauth2/token")
        .form(&[
            ("client_id", request.client_id.as_str()),
            ("grant_type", "authorization_code"),
            ("code", request.code.as_str()),
            ("redirect_uri", request.redirect_uri.as_str()),
            ("code_verifier", request.code_verifier.as_str()),
        ])
        .send()
        .await
        .map_err(|error| error.to_string())?;
    let status = response.status();
    if !status.is_success() {
        return Err(format!("OAuth token exchange failed with HTTP {status}"));
    }
    response.json::<OAuthTokenResponse>().await.map_err(|error| error.to_string())
}
