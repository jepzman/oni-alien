//! Who is calling (chapter 5): staff signed in with a password and holding a session cookie, or a till holding a
//! token. Passwords are hashed with Argon2id; session and till tokens are random and stored only as SHA-256.
use std::sync::LazyLock;

use argon2::Argon2;
use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use axum::extract::FromRequestParts;
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use sha2::{Digest, Sha256};
use sqlx::PgPool;

use crate::AppState;
use crate::errors::ApiError;

pub const SESSION_COOKIE: &str = "bo_session";

// ANCHOR: secrets
/// A password's Argon2id hash, as a PHC string with its own random salt: `$argon2id$v=19$m=…$…`.
pub fn hash_password(password: &str) -> String {
    Argon2::default()
        .hash_password(password.as_bytes())
        .expect("hashing a password")
        .to_string()
}

pub fn password_matches(password: &str, stored: &str) -> bool {
    PasswordHash::new(stored).is_ok_and(|hash| {
        Argon2::default()
            .verify_password(password.as_bytes(), &hash)
            .is_ok()
    })
}

/// A new random token: 32 bytes from the operating system's generator, as 64 hex digits.
pub fn new_token() -> String {
    let mut bytes = [0u8; 32];
    rand::fill(&mut bytes);
    hex::encode(bytes)
}

/// What the database keeps of a token. A fast hash is right here, unlike for passwords: the token is 256 random
/// bits, so there's nothing to guess.
pub fn token_hash(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}
// ANCHOR_END: secrets

/// The session cookie, for the API's sign-in (chapter 5) and the web app's (chapter 11): HttpOnly (page scripts
/// can't read it), Secure (HTTPS only; browsers and curl make an exception for localhost), SameSite=Lax (not sent
/// on cross-site POSTs, which is what keeps forms on other sites from using it), gone after 8 hours.
pub fn session_cookie(token: String) -> Cookie<'static> {
    Cookie::build((SESSION_COOKIE, token))
        .http_only(true)
        .secure(true)
        .same_site(SameSite::Lax)
        .path("/")
        .max_age(time::Duration::hours(8))
        .build()
}

// ANCHOR: caller
/// Staff roles, in increasing power.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Role {
    Cashier,
    Manager,
    Owner,
}

impl Role {
    pub fn parse(text: &str) -> Option<Role> {
        match text {
            "cashier" => Some(Role::Cashier),
            "manager" => Some(Role::Manager),
            "owner" => Some(Role::Owner),
            _ => None,
        }
    }
}

/// Who made the request. A handler that takes a `Caller` argument can't be reached without one: the extractor
/// answers 401 first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Caller {
    Staff { username: String, role: Role },
    Till { name: String },
}

impl Caller {
    /// Who to name in the books and the logs: the staff member's username, or "till <name>".
    pub fn name(&self) -> String {
        match self {
            Caller::Staff { username, .. } => username.clone(),
            Caller::Till { name } => format!("till {name}"),
        }
    }

    /// Refuses with 403 unless the caller is staff with at least `role`. Tills only read.
    pub fn require(&self, role: Role) -> Result<(), ApiError> {
        match self {
            Caller::Staff { role: r, .. } if *r >= role => Ok(()),
            _ => {
                let refusal = match role {
                    Role::Cashier => "this needs a cashier or above",
                    Role::Manager => "this needs a manager or above",
                    Role::Owner => "only the owner may do this",
                };
                Err(ApiError::Forbidden(refusal.into()))
            }
        }
    }
}

impl FromRequestParts<AppState> for Caller {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Caller, ApiError> {
        if let Some(token) = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok()?.strip_prefix("Bearer "))
        {
            return till(&state.pool, token).await;
        }
        match CookieJar::from_headers(&parts.headers).get(SESSION_COOKIE) {
            Some(cookie) => session(&state.pool, cookie.value()).await,
            None => Err(ApiError::Unauthorized(
                "sign in, or send a till token".into(),
            )),
        }
    }
}
// ANCHOR_END: caller

async fn till(pool: &PgPool, token: &str) -> Result<Caller, ApiError> {
    let name = sqlx::query_scalar!(
        "SELECT till_name FROM till_tokens WHERE token_hash = $1 AND revoked_at IS NULL",
        token_hash(token)
    )
    .fetch_optional(pool)
    .await
    .map_err(|e| ApiError::from(crate::db::Failure::Database(e)))?;
    name.map(|name| Caller::Till { name })
        .ok_or_else(|| ApiError::Unauthorized("unknown or revoked till token".into()))
}

/// The staff member a session token belongs to (the web app asks this right after signing in, chapter 11).
pub async fn session(pool: &PgPool, token: &str) -> Result<Caller, ApiError> {
    let row = sqlx::query!(
        "SELECT s.username, s.role FROM sessions JOIN staff s ON s.id = sessions.staff_id
         WHERE sessions.token_hash = $1 AND sessions.expires_at > now()",
        token_hash(token)
    )
    .fetch_optional(pool)
    .await
    .map_err(|e| ApiError::from(crate::db::Failure::Database(e)))?;
    let row =
        row.ok_or_else(|| ApiError::Unauthorized("your session has ended: sign in again".into()))?;
    let role = Role::parse(&row.role).expect("the database only holds known roles");
    Ok(Caller::Staff {
        username: row.username,
        role,
    })
}

// ANCHOR: sign_in
/// Checks a username and password and starts an 8-hour session. Returns the new session's token, for the cookie.
/// A wrong username and a wrong password get the same answer, so the API doesn't reveal who has an account.
pub async fn sign_in(pool: &PgPool, username: &str, password: &str) -> Result<String, ApiError> {
    let staff = sqlx::query!(
        "SELECT id, password_hash FROM staff WHERE username = $1",
        username
    )
    .fetch_optional(pool)
    .await
    .map_err(|e| ApiError::from(crate::db::Failure::Database(e)))?;
    // With no such user, check against a dummy hash anyway, so both failures take the same time.
    static DUMMY: LazyLock<String> = LazyLock::new(|| hash_password("no such user"));
    let stored = staff
        .as_ref()
        .map_or(DUMMY.as_str(), |s| s.password_hash.as_str());
    // ANCHOR: blocking
    // Argon2 is meant to be slow: tens of milliseconds of CPU and 19 MB of memory per check. Run on an async
    // worker thread, it holds that thread and every request queued on it (chapter 23); on the blocking pool it
    // holds only itself.
    let (password, stored) = (password.to_string(), stored.to_string());
    let matches = tokio::task::spawn_blocking(move || password_matches(&password, &stored))
        .await
        .expect("the password check doesn't panic");
    // ANCHOR_END: blocking
    let Some(staff) = staff.filter(|_| matches) else {
        tracing::warn!(username, "sign-in refused"); // never the password, not even a wrong one
        return Err(ApiError::Unauthorized("wrong username or password".into()));
    };
    tracing::info!(username, "signed in");
    let token = new_token();
    sqlx::query!(
        "INSERT INTO sessions (token_hash, staff_id, expires_at) VALUES ($1, $2, now() + interval '8 hours')",
        token_hash(&token),
        staff.id
    )
    .execute(pool)
    .await
    .map_err(|e| ApiError::from(crate::db::Failure::Database(e)))?;
    Ok(token)
}
// ANCHOR_END: sign_in

pub async fn sign_out(pool: &PgPool, token: &str) -> Result<(), ApiError> {
    sqlx::query!(
        "DELETE FROM sessions WHERE token_hash = $1",
        token_hash(token)
    )
    .execute(pool)
    .await
    .map_err(|e| ApiError::from(crate::db::Failure::Database(e)))?;
    Ok(())
}

// ANCHOR: admin
/// Adds a staff member (the command line uses this; there's no sign-up page).
pub async fn add_staff(
    pool: &PgPool,
    username: &str,
    password: &str,
    role: Role,
) -> Result<(), sqlx::Error> {
    let role = format!("{role:?}").to_lowercase();
    let mut tx = pool.begin().await?;
    // The audit trail (chapter 19) names the command line as the actor: there's no signed-in user here.
    sqlx::query("SELECT set_config('app.actor', 'command line', true)")
        .execute(&mut *tx)
        .await?;
    sqlx::query!(
        "INSERT INTO staff (username, password_hash, role) VALUES ($1, $2, $3)",
        username,
        hash_password(password),
        role
    )
    .execute(&mut *tx)
    .await?;
    tx.commit().await
}

/// Creates a till's token and returns it. It's shown once: only its hash is kept.
/// Rotation (chapter 22): revokes every token of `till_name` except the newest, once the till uses the newest.
/// Returns how many were revoked. Revoked tokens are kept, marked, so the audit trail can still name them.
pub async fn revoke_old_till_tokens(pool: &PgPool, till_name: &str) -> Result<u64, sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query("SELECT set_config('app.actor', 'command line', true)")
        .execute(&mut *tx)
        .await?;
    let done = sqlx::query!(
        "UPDATE till_tokens SET revoked_at = now()
         WHERE till_name = $1 AND revoked_at IS NULL
           AND created_at < (SELECT max(created_at) FROM till_tokens WHERE till_name = $1)",
        till_name
    )
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(done.rows_affected())
}

pub async fn new_till_token(pool: &PgPool, till_name: &str) -> Result<String, sqlx::Error> {
    let token = new_token();
    let mut tx = pool.begin().await?;
    sqlx::query("SELECT set_config('app.actor', 'command line', true)")
        .execute(&mut *tx)
        .await?;
    sqlx::query!(
        "INSERT INTO till_tokens (token_hash, till_name) VALUES ($1, $2)",
        token_hash(&token),
        till_name
    )
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(token)
}
// ANCHOR_END: admin

#[cfg(test)]
mod tests {
    use super::*;

    // ANCHOR: tests
    #[test]
    fn passwords_are_salted_and_verified() {
        let (a, b) = (
            hash_password("kapetinapay2026"),
            hash_password("kapetinapay2026"),
        );
        assert!(a.starts_with("$argon2id$") && a != b); // a new salt each time
        assert!(password_matches("kapetinapay2026", &a));
        assert!(!password_matches("kapetinapay2025", &a));
        assert!(!password_matches("anything", "not a hash"));
    }

    #[test]
    fn roles_are_ordered_and_tills_only_read() {
        let manager = Caller::Staff {
            username: "ana".into(),
            role: Role::Manager,
        };
        assert!(manager.require(Role::Cashier).is_ok() && manager.require(Role::Manager).is_ok());
        assert!(manager.require(Role::Owner).is_err());
        assert!(
            Caller::Till {
                name: "Counter 1".into()
            }
            .require(Role::Cashier)
            .is_err()
        );
        assert_eq!(token_hash(&new_token()).len(), 64);
    }
    // ANCHOR_END: tests
}
