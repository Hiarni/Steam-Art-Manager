use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
use tauri::AppHandle;
use tauri_plugin_http::reqwest;
use tokio::time::{sleep, timeout};
use tokio_tungstenite::{connect_async, tungstenite::Message};

use crate::{
    steam::js_functions::{GET_STEAM_APPS_JS, GET_STEAM_FILTER_DATA_JS},
    utils::logger,
};

/// Check is Steam's CEF Debugger is enabled
pub fn check_cef_debugging(app_handle: &AppHandle, steam_path: &Path) -> bool {
    let exists_res = fs::exists(steam_path.join(".cef-enable-remote-debugging"));

    if exists_res.is_err() {
        let err = exists_res.err().unwrap();
        let message = format!(
            "Failed to check if CEF Debug is enabled. Error: {}",
            err.to_string()
        );

        logger::log_core(app_handle, &message, 1);

        return false;
    }

    return exists_res.unwrap();
}

#[tauri::command]
/// IPC wrapper for checking if CEF Debug is enabled.
pub async fn check_cef_debugging_frontend(app_handle: AppHandle, steam_path: PathBuf) -> bool {
    // ? The debugger can also be enabled by a start parameter, which doesn't create the file.
    return check_cef_debugging(&app_handle, &steam_path)
        || find_shared_js_context(&app_handle).await.is_some();
}

#[derive(Deserialize)]
struct CEFTarget {
    title: String,
    #[serde(rename = "webSocketDebuggerUrl")]
    ws_url: Option<String>,
}

/// Gets the Websocket URL for the SharedJSContext window of the Steam CEF.
pub async fn find_shared_js_context(app_handle: &AppHandle) -> Option<String> {
    let targets_request_res = reqwest::Client::new()
        .get("http://localhost:8080/json")
        .timeout(Duration::from_secs(2))
        .send()
        .await;
    if targets_request_res.is_err() {
        let err = targets_request_res.err().unwrap();
        let message = format!(
            "Failed to connect to CEF Debugger. Error: {}",
            err.to_string()
        );

        logger::log_core(app_handle, &message, 1);
        return None;
    }
    let targets_response = targets_request_res.unwrap();

    let targets_text_res = targets_response.text().await;
    if targets_text_res.is_err() {
        let err = targets_text_res.err().unwrap();
        let message = format!(
            "Failed to convert CEF targets to text. Error: {}",
            err.to_string()
        );

        logger::log_core(app_handle, &message, 1);
        return None;
    }
    let targets_text = targets_text_res.unwrap();

    return find_shared_js_url(&targets_text);
}

/// Finds the SharedJSContext in the targets. Any other program could be using the port as well.
fn find_shared_js_url(targets_text: &str) -> Option<String> {
    let targets: Vec<CEFTarget> = serde_json::from_str(targets_text).ok()?;

    return targets
        .into_iter()
        .find(|t| t.title == "SharedJSContext")
        .and_then(|t| t.ws_url);
}

#[tauri::command]
/// IPC wrapper for finding the SharedJSContext. Steam needs a while until it is available.
pub async fn find_shared_js_context_frontend(app_handle: AppHandle) -> Option<String> {
    let deadline = Instant::now() + Duration::from_secs(30);

    loop {
        let ws_url = find_shared_js_context(&app_handle).await;
        if ws_url.is_some() || Instant::now() > deadline {
            return ws_url;
        }

        sleep(Duration::from_secs(1)).await;
    }
}

/// Injects the provided javascript into the Steam Client
async fn inject_js(ws_url: &str, expr: &str) -> Result<String, String> {
    let (mut ws, _) = connect_async(ws_url).await.map_err(|e| e.to_string())?;

    let req = json!({
        "id": 1,
        "method": "Runtime.evaluate",
        "params": { "expression": expr, "awaitPromise": true, "returnByValue": true }
    });

    ws.send(Message::Text(req.to_string().into()))
        .await
        .map_err(|e| e.to_string())?;

    while let Some(message) = ws.next().await {
        let Message::Text(txt) = message.map_err(|e| e.to_string())? else {
            continue;
        };
        let message_response: Value = serde_json::from_str(&txt).map_err(|e| e.to_string())?;

        if message_response["id"] == 1 {
            return message_response["result"]["result"]["value"]
                .as_str()
                .map(String::from)
                .ok_or_else(|| "Steam didn't return any data".to_owned());
        }
    }

    return Err("The connection to Steam was closed".to_owned());
}

/// Runs the javascript in the Steam Client, but doesn't wait forever.
async fn run_in_client(ws_url: &str, expr: &str) -> Result<String, String> {
    return timeout(Duration::from_secs(60), inject_js(ws_url, expr))
        .await
        .map_err(|_| "Steam didn't answer in time".to_owned())?;
}

#[tauri::command]
/// IPC wrapper for getting the user's apps based on the steam.
pub async fn get_client_apps_frontend(ws_url: String) -> Result<String, String> {
    return run_in_client(&ws_url, GET_STEAM_APPS_JS).await;
}

#[tauri::command]
/// IPC wrapper for getting the client's filter data.
pub async fn get_client_filter_data_frontend(ws_url: String) -> Result<String, String> {
    return run_in_client(&ws_url, GET_STEAM_FILTER_DATA_JS).await;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_steam_targets_are_accepted() {
        assert_eq!(find_shared_js_url("<html></html>"), None);
        assert_eq!(find_shared_js_url("[{\"title\":\"Other\"}]"), None);
        assert_eq!(
            find_shared_js_url(
                "[{\"title\":\"SharedJSContext\",\"webSocketDebuggerUrl\":\"ws://x\"}]"
            ),
            Some("ws://x".to_owned())
        );
    }
}
