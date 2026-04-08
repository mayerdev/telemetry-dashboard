use serde::Deserialize;
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
pub struct LoginRequest {
    #[validate(length(min = 3, max = 255, message = "Username must be between 3 and 255 characters"))]
    pub username: String,
    
    #[validate(length(min = 6, max = 255, message = "Password must be between 6 and 255 characters"))]
    pub password: String,
}
