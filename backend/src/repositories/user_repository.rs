use diesel::{OptionalExtension, QueryDsl, RunQueryDsl};
use diesel::ExpressionMethods;
use crate::models::user::User;
use crate::schema::users;
use crate::state::DbPool;

pub struct UserRepository;

impl UserRepository {
    pub fn find_by_username_and_password(
        pool: &DbPool,
        username: &str,
        password: &str,
    ) -> anyhow::Result<Option<User>> {
        let mut conn = pool.get()?;

        let user = users::table
            .filter(users::username.eq(username))
            .filter(users::password.eq(password))
            .filter(users::active.eq(true))
            .first::<User>(&mut conn)
            .optional()?;

        Ok(user)
    }
}
