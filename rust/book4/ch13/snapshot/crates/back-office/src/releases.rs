//! Book 4, chapter 12: tills in the field run older versions than the back office. The back office keeps the oldest
//! version it accepts sales and refunds from; a till sends its version with every request.
use crate::errors::ApiError;
use semver::Version;
use sqlx::PgPool;

/// The header a till sends its version in: "till-version: 0.2.0".
pub const TILL_VERSION: &str = "till-version";

// ANCHOR: check
/// Whether a till that sent `sent` (its `till-version` header) may post sales and refunds. A till without the header
/// is older than this chapter, so it counts as 0.0.0: accepted until a minimum is set, refused after.
pub fn check(minimum: &Version, sent: Option<&str>) -> Result<(), ApiError> {
    let version = match sent {
        None => Version::new(0, 0, 0),
        Some(text) => Version::parse(text.trim()).map_err(|_| {
            ApiError::BadRequest(format!("{TILL_VERSION} is not a version: {text:?}"))
        })?,
    };
    if version < *minimum {
        return Err(ApiError::UpgradeRequired {
            sent: version.to_string(),
            minimum: minimum.to_string(),
        });
    }
    Ok(())
}
// ANCHOR_END: check

pub async fn minimum(pool: &PgPool) -> Result<Version, ApiError> {
    let text: String = sqlx::query_scalar("SELECT min_version FROM till_policy")
        .fetch_one(pool)
        .await
        .map_err(|e| ApiError::from(crate::db::Failure::Database(e)))?;
    Ok(Version::parse(&text).expect("the policy holds a version"))
}

// ANCHOR: raise
/// The tills that last reported a version older than `version` in the past 30 days: the ones a new minimum would
/// stop. Tills not heard from in 30 days are left out, so a till retired without telling anyone doesn't block it.
pub async fn left_behind(
    pool: &PgPool,
    version: &Version,
) -> Result<Vec<(String, String)>, ApiError> {
    let rows: Vec<(String, String)> = sqlx::query_as(
        "SELECT till, version FROM till_status WHERE last_seen_at > now() - interval '30 days' ORDER BY till",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| ApiError::from(crate::db::Failure::Database(e)))?;
    Ok(rows
        .into_iter()
        .filter(|(_, v)| Version::parse(v).map_or(true, |v| v < *version))
        .collect())
}

/// Sets the minimum. Refuses while a till still runs an older version, unless `force`: raising it then would stop
/// that till's sales from reaching the books (they'd wait in its outbox, not be lost).
pub async fn set_minimum(
    pool: &PgPool,
    version: &Version,
    by: &str,
    force: bool,
) -> Result<(), ApiError> {
    let behind = left_behind(pool, version).await?;
    if !behind.is_empty() && !force {
        let list: Vec<String> = behind
            .iter()
            .map(|(till, v)| format!("{till} ({v})"))
            .collect();
        return Err(ApiError::Conflict(format!(
            "not yet: {} still run(s) an older version; update them first, or pass --force",
            list.join(", ")
        )));
    }
    sqlx::query("UPDATE till_policy SET min_version = $1, changed_at = now(), changed_by = $2")
        .bind(version.to_string())
        .bind(by)
        .execute(pool)
        .await
        .map_err(|e| ApiError::from(crate::db::Failure::Database(e)))?;
    Ok(())
}
// ANCHOR_END: raise

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn older_tills_are_refused_once_a_minimum_is_set() {
        let none = Version::new(0, 0, 0);
        let v020 = Version::new(0, 2, 0);
        assert!(
            check(&none, None).is_ok(),
            "no minimum: tills from before this chapter still post"
        );
        assert!(check(&v020, Some("0.2.0")).is_ok());
        assert!(
            check(&v020, Some("0.10.0")).is_ok(),
            "compared as versions, not as text"
        );
        assert!(matches!(
            check(&v020, Some("0.1.9")),
            Err(ApiError::UpgradeRequired { .. })
        ));
        assert!(matches!(
            check(&v020, None),
            Err(ApiError::UpgradeRequired { .. })
        ));
        assert!(matches!(
            check(&v020, Some("two")),
            Err(ApiError::BadRequest(_))
        ));
    }
}
