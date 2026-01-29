use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Mutex;
use tauri::AppHandle;
use tauri_plugin_keyring::KeyringExt;

const AUTH_URL: &str = "https://oauth-pro-duoxme.fermax.io/oauth/token";
const BASE_URL: &str = "https://pro-duoxme.fermax.io";

const COMMON_HEADERS: &[(&str, &str)] = &[
    ("app-version", "3.2.1"),
    ("accept-language", "en-ES;q=1.0, es-ES;q=0.9, ru-ES;q=0.8"),
    ("phone-os", "16.4"),
    (
        "user-agent",
        "Blue/3.2.1 (com.fermax.bluefermax; build:3; iOS 16.4.0) Alamofire/3.2.1",
    ),
    ("phone-model", "iPad14,5"),
    ("app-build", "3"),
];

const AUTH_BASIC: &str =
    "Basic ZHB2N2lxejZlZTVtYXptMWlxOWR3MWQ0MnNseXV0NDhrajBtcDVmdm81OGo1aWg6Yzd5bGtxcHVqd2FoODV5aG5wcnYwd2R2eXp1dGxjbmt3NHN6OTBidWxkYnVsazE=";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenData {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
struct OAuthTokenResponse {
    access_token: String,
    token_type: String,
    refresh_token: String,
    expires_in: i64,
    scope: String,
    jti: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AccessId {
    pub block: i32,
    pub subblock: i32,
    pub number: i32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AccessDoor {
    pub title: String,
    #[serde(rename = "accessId")]
    pub access_id: AccessId,
    pub visible: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Pairing {
    pub id: String,
    #[serde(rename = "deviceId")]
    pub device_id: String,
    #[serde(rename = "userId")]
    pub user_id: Option<String>,
    #[serde(rename = "userEmail")]
    pub user_email: Option<String>,
    pub tag: String,
    #[serde(rename = "logicalId")]
    pub logical_id: Option<String>,
    #[serde(rename = "installationId")]
    pub installation_id: Option<String>,
    #[serde(rename = "numBlock")]
    pub num_block: Option<i32>,
    #[serde(rename = "numSubblock")]
    pub num_subblock: Option<i32>,
    #[serde(rename = "numUnit")]
    pub num_unit: Option<i32>,
    pub status: String,
    #[serde(rename = "isMaster")]
    pub master: bool,
    pub enabled: Option<bool>,
    #[serde(rename = "isDisabled")]
    pub is_disabled: Option<bool>,
    #[serde(rename = "updatedAt")]
    pub updated_at: i64,
    #[serde(rename = "createdAt")]
    pub created_at: i64,
    #[serde(rename = "appBuild")]
    pub app_build: Option<i32>,
    #[serde(rename = "appVersion")]
    pub app_version: Option<String>,
    #[serde(rename = "phoneModel")]
    pub phone_model: Option<String>,
    #[serde(rename = "phoneOS")]
    pub phone_os: Option<String>,
    pub home: Option<String>,
    pub address: Option<String>,
    #[serde(rename = "accessDoorMap")]
    pub access_door_map: Option<HashMap<String, AccessDoor>>,
}

#[allow(dead_code)]
#[derive(Debug, Serialize, Deserialize)]
pub struct User {
    pub email: String,
    pub locale: String,
    #[serde(rename = "acceptSharing")]
    pub accept_sharing: bool,
    #[serde(rename = "acceptPrivacy")]
    pub accept_privacy: bool,
    pub enabled: bool,
    #[serde(rename = "createdAt")]
    pub created_at: String,
    pub country: String,
    pub city: String,
    pub area: String,
    pub zone: String,
    pub subzone: String,
    pub pin: Option<String>,
    #[serde(rename = "pinDate")]
    pub pin_date: Option<String>,
    #[serde(rename = "uniqueSession")]
    pub unique_session: bool,
    pub provider: Option<String>,
    pub name: Option<String>,
}

pub struct BlueClient {
    client: reqwest::Client,
    token_data: Mutex<Option<TokenData>>,
    app_handle: AppHandle,
    use_cache: bool,
}

const SERVICE_NAME: &str = "fermax-blue";
const TOKEN_KEY: &str = "oauth_token";

impl BlueClient {
    pub fn new(app_handle: &AppHandle, use_cache: bool) -> Result<Self> {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(10))
            .build()?;

        let mut blue_client = BlueClient {
            client,
            token_data: Mutex::new(None),
            app_handle: app_handle.clone(),
            use_cache,
        };

        if use_cache {
            blue_client.load_cached_token()?;
        }

        Ok(blue_client)
    }

    fn save_token(&self, token_data: &TokenData) -> Result<()> {
        if !self.use_cache {
            return Ok(());
        }
        let json = serde_json::to_string(token_data)?;
        self.app_handle
            .keyring()
            .set_password(SERVICE_NAME, TOKEN_KEY, &json)
            .map_err(|e| anyhow::anyhow!("Failed to save token to keyring: {}", e))?;
        Ok(())
    }

    fn load_cached_token(&mut self) -> Result<()> {
        if !self.use_cache {
            return Ok(());
        }

        let json = match self.app_handle.keyring().get_password(SERVICE_NAME, TOKEN_KEY) {
            Ok(Some(j)) => j,
            Ok(None) => return Ok(()),
            Err(_) => return Ok(()),
        };

        let token_data: TokenData = serde_json::from_str(&json)
            .map_err(|e| anyhow::anyhow!("Failed to parse cached token: {}", e))?;
        *self.token_data.lock().unwrap() = Some(token_data);
        Ok(())
    }

    pub fn needs_auth(&self) -> bool {
        self.token_data.lock().unwrap().is_none()
    }

    pub fn needs_refresh(&self) -> bool {
        let token_data = self.token_data.lock().unwrap();
        match token_data.as_ref() {
            None => true,
            Some(token) => Utc::now() >= token.expires_at,
        }
    }

    pub async fn auth(&self, username: &str, password: &str) -> Result<()> {
        let params = [
            ("grant_type", "password"),
            ("username", username),
            ("password", password),
        ];

        let response = self
            .client
            .post(AUTH_URL)
            .header("Authorization", AUTH_BASIC)
            .header("Content-Type", "application/x-www-form-urlencoded")
            .form(&params)
            .send()
            .await?;

        self.handle_oauth_response(response).await
    }

    pub async fn refresh_token(&self) -> Result<()> {
        let refresh_token = {
            let token_data = self.token_data.lock().unwrap();
            token_data
                .as_ref()
                .context("No token to refresh")?
                .refresh_token
                .clone()
        };

        let params = [
            ("grant_type", "refresh_token"),
            ("refresh_token", &refresh_token),
        ];

        let response = self
            .client
            .post(AUTH_URL)
            .header("Authorization", AUTH_BASIC)
            .header("Content-Type", "application/x-www-form-urlencoded")
            .form(&params)
            .send()
            .await?;

        self.handle_oauth_response(response).await
    }

    async fn handle_oauth_response(&self, response: reqwest::Response) -> Result<()> {
        if response.status().is_success() {
            let oauth_response: OAuthTokenResponse = response.json().await?;
            let now = Utc::now();
            let expires_at = now + chrono::Duration::seconds(oauth_response.expires_in);

            let token_data = TokenData {
                access_token: oauth_response.access_token,
                refresh_token: oauth_response.refresh_token,
                expires_at,
            };

            *self.token_data.lock().unwrap() = Some(token_data.clone());
            self.save_token(&token_data)?;
            Ok(())
        } else {
            let status = response.status();
            let text = response.text().await?;
            anyhow::bail!("Auth error: {} - {}", status, text);
        }
    }

    fn get_access_token(&self) -> Result<String> {
        let token_data = self.token_data.lock().unwrap();
        Ok(token_data
            .as_ref()
            .context("Not authenticated")?
            .access_token
            .clone())
    }

    fn add_common_headers(&self, request: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        let mut req = request;
        for (key, value) in COMMON_HEADERS {
            req = req.header(*key, *value);
        }
        req
    }

    pub async fn pairings(&self) -> Result<Vec<Pairing>> {
        let access_token = self.get_access_token()?;
        let request = self
            .client
            .get(&format!("{}/pairing/api/v3/pairings/me", BASE_URL))
            .header("Authorization", format!("Bearer {}", access_token))
            .header("Content-Type", "application/json");
        
        let request = self.add_common_headers(request);
        let response = request.send().await?;

        if response.status().is_success() {
            let text = response.text().await?;
            if text.is_empty() {
                return Ok(Vec::new());
            }
            match serde_json::from_str::<Vec<Pairing>>(&text) {
                Ok(pairings) => Ok(pairings),
                Err(e) => {
                    anyhow::bail!("Failed to parse pairings response: {}. Response body (first 500 chars): {}", e, &text.chars().take(500).collect::<String>());
                }
            }
        } else {
            let status = response.status();
            let text = response.text().await?;
            anyhow::bail!("Failed to get pairings: {} - {}", status, text);
        }
    }

    pub async fn directed_opendoor(&self, device_id: &str, access_id: &AccessId) -> Result<String> {
        let access_token = self.get_access_token()?;
        let request = self
            .client
            .post(&format!(
                "{}/deviceaction/api/v1/device/{}/directed-opendoor",
                BASE_URL, device_id
            ))
            .header("Authorization", format!("Bearer {}", access_token))
            .header("Content-Type", "application/json")
            .json(access_id);
        
        let request = self.add_common_headers(request);
        let response = request.send().await?;

        if response.status().is_success() {
            Ok(response.text().await?)
        } else {
            let status = response.status();
            let text = response.text().await?;
            anyhow::bail!("Failed to open door: {} - {}", status, text);
        }
    }

    pub async fn f1(&self, device_id: &str) -> Result<String> {
        let access_token = self.get_access_token()?;
        let payload = serde_json::json!({
            "deviceID": device_id
        });

        let request = self
            .client
            .post(&format!(
                "{}/deviceaction/api/v1/device/{}/f1",
                BASE_URL, device_id
            ))
            .header("Authorization", format!("Bearer {}", access_token))
            .header("Content-Type", "application/json")
            .json(&payload);
        
        let request = self.add_common_headers(request);
        let response = request.send().await?;

        if response.status().is_success() {
            Ok(response.text().await?)
        } else {
            let status = response.status();
            let text = response.text().await?;
            anyhow::bail!("Failed to call F1: {} - {}", status, text);
        }
    }

    #[allow(dead_code)]
    pub async fn get_user_info(&self) -> Result<User> {
        let access_token = self.get_access_token()?;
        let request = self
            .client
            .get(&format!("{}/user/api/v1/users/me", BASE_URL))
            .header("Authorization", format!("Bearer {}", access_token))
            .header("Content-Type", "application/json");
        
        let request = self.add_common_headers(request);
        let response = request.send().await?;

        if response.status().is_success() {
            let user: User = response.json().await?;
            Ok(user)
        } else {
            let status = response.status();
            let text = response.text().await?;
            anyhow::bail!("Failed to get user info: {} - {}", status, text);
        }
    }
}
