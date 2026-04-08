use crate::state::AppState;
use actix_web::{App, HttpServer, middleware, web, HttpResponse};
use actix_web::web::JsonConfig;
use actix_web_validator::JsonConfig as ValidatorJsonConfig;
use serde_json::json;

mod config;
mod db;
mod http;
mod state;
mod models;
mod schema;
mod repositories;

#[actix_web::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    let config = config::Config::new().expect("Failed to load config");

    let db_pool = db::create_pool(&config.database_url)?;
    db::run_migrations(&db_pool)?;

    let state = web::Data::new(AppState { db: db_pool });

    tracing::info!("Starting server on {}", config.listen_address);

    HttpServer::new(move || {
        App::new()
            .app_data(state.clone())
            .app_data(
                JsonConfig::default()
                    .error_handler(|err, req| {
                        let response = HttpResponse::UnprocessableEntity().json(
                            json!({ "error": err.to_string() })
                        );

                        actix_web::error::InternalError::from_response(err, response).into()
                    })
            )
            .app_data(
                ValidatorJsonConfig::default()
                    .error_handler(|err, req| {
                        let response = HttpResponse::UnprocessableEntity().json(
                            json!({ "error": err.to_string() })
                        );

                        actix_web::error::InternalError::from_response(err, response).into()
                    })
            )
            .configure(http::routes::setup)
    })
    .bind(config.listen_address)?
    .run()
    .await?;

    Ok(())
}
