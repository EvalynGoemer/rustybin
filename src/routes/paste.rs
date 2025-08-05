use axum::{extract::Path, http::StatusCode, response::IntoResponse, Json};
use serde::{Deserialize, Serialize};

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

static COUNTER: OnceLock<Mutex<i32>> = OnceLock::new();
static PASTES: OnceLock<Mutex<HashMap<i32, Paste>>> = OnceLock::new();

pub fn get_counter() -> &'static Mutex<i32> {
    COUNTER.get_or_init(|| Mutex::new(0))
}

pub fn get_pastes() -> &'static Mutex<HashMap<i32, Paste>> {
    PASTES.get_or_init(|| Mutex::new(HashMap::new()))
}

pub async fn gett(Path(id): Path<i32>) -> impl IntoResponse {
    let pastes = get_pastes().lock().unwrap();

    match pastes.get(&id) {
        Some(content) => content.paste_data.clone().into_response(),
        None => (StatusCode::NOT_FOUND, "Paste not found").into_response(),
    }
}

pub async fn postt(Json(payload): Json<UploadPaste>) -> impl IntoResponse {
    if payload.paste_data.len() > 65536 {
        return (StatusCode::PAYLOAD_TOO_LARGE, "Paste too large").into_response();
    }

    let mut counter = get_counter().lock().unwrap();
    *counter += 1;

    let mut pastes = get_pastes().lock().unwrap();
    pastes.insert(*counter, Paste {
        paste_data: payload.paste_data.clone(),
    });

    format!("{}", *counter).into_response()
}

#[derive(Deserialize)]
pub struct UploadPaste {
    paste_data: String,
}

#[derive(Serialize)]
pub struct Paste {
    paste_data: String,
}
