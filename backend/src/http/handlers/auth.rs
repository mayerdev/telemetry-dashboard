use crate::state::AppState;
use actix_web::{Error, HttpResponse, web};
use actix_web_validator::Json;
use serde_json::json;
use crate::http::dto::login_request::LoginRequest;

pub async fn login(
    state: web::Data<AppState>,
    body: Json<LoginRequest>,
) -> Result<HttpResponse, Error> {
    Ok(HttpResponse::Ok().json(json!({ "message": "Login successful", "username": body.username })))
}
