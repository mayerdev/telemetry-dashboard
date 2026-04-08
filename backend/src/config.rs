#[derive(Debug, Clone)]
pub struct Config {
    pub database_url: String,
    pub listen_address: String,
}

impl Config {
    pub fn new() -> Result<Config, dotenvy::Error> {
        dotenvy::dotenv().ok();
        
        Ok(Self {
            database_url: std::env::var("DATABASE_URL").expect("DATABASE_URL must be set"),
            listen_address: std::env::var("LISTEN_ADDRESS").expect("LISTEN_ADDRESS must be set"),
        })
    }
}