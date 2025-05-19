use anyhow::{Context, Result};
use lldap_auth::{opaque, registration};
use reqwest::Client;
use reqwest::Url;
use serde::Serialize;
use wasm_bindgen::prelude::*;

fn append_to_url(base_url: &str, path: &str) -> Url {
    let mut new_url = Url::parse(base_url).unwrap();
    new_url.path_segments_mut().unwrap().extend(path.split('/'));
    new_url
}

async fn call_server(url: Url, token: &str, body: impl Serialize) -> Result<String> {
    let client = Client::new();
    let request = client
        .post(url)
        .header("Content-Type", "application/json")
        .bearer_auth(token)
        .body(serde_json::to_string(&body)?);
    let response = request.send().await?.error_for_status()?;
    let response_text = response.text().await?;
    Ok(response_text)
}

async fn register_start(
    base_url: &str,
    token: &str,
    request: registration::ClientRegistrationStartRequest,
) -> Result<registration::ServerRegistrationStartResponse> {
    let request = Some(request);
    let data = call_server(
        append_to_url(&base_url, "auth/opaque/register/start"),
        token,
        request,
    ).await?;
    serde_json::from_str(&data).context("Could not parse response")
}

async fn register_finish(
    base_url: &str,
    token: &str,
    request: registration::ClientRegistrationFinishRequest,
) -> Result<()> {
    let request = Some(request);
    call_server(
        append_to_url(&base_url, "auth/opaque/register/finish"),
        token,
        request,
    )
    .await.map(|_| ())
}

#[wasm_bindgen]
pub async fn change_password(base_url: &str, token: &str, username: &str, password: &str) -> Result<(), JsValue> {
    let mut rng: rand::rngs::OsRng = rand::rngs::OsRng;
    let registration_start_request =
        opaque::client::registration::start_registration(password.as_bytes(), &mut rng)
            .context("LLDAP: Could not initiate password change")
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
    
    let start_request = registration::ClientRegistrationStartRequest {
        username: username.into(),
        registration_start_request: registration_start_request.message,
    };
    let res = register_start(&base_url, &token, start_request)
        .await.map_err(|e| JsValue::from_str(&e.to_string()))?;

    let registration_finish = opaque::client::registration::finish_registration(
        registration_start_request.state,
        res.registration_response,
        &mut rng,
    )
    .context("LLDAP: Error during password change")
    .map_err(|e| JsValue::from_str(&e.to_string()))?;

    let req = registration::ClientRegistrationFinishRequest {
        server_data: res.server_data,
        registration_upload: registration_finish.message,
    };

    register_finish(&base_url, &token, req)
        .await.map_err(|e| JsValue::from_str(&e.to_string()))?;
    
    Ok(())
}
