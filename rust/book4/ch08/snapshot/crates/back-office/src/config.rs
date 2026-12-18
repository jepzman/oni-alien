//! Configuration and secrets (chapter 22). Every setting the server reads, in one typed struct, from layers that
//! override each other: built-in defaults, then a TOML file if BACK_OFFICE_CONFIG names one, then environment
//! variables. Secrets come from files where possible, never from the command line, and never print.
use std::fmt;
use std::net::SocketAddr;
use std::path::PathBuf;

use figment::providers::{Env, Format, Serialized, Toml};
use figment::{Figment, Profile};
use serde::{Deserialize, Serialize};

// ANCHOR: secret
/// A value that must not leak: `Debug` and `Display` print "[redacted]", so a secret logged by mistake, in a
/// config dump or an error, shows nothing. The only way to the value is `expose`, which is easy to search for.
#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Secret(String);

impl Secret {
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(if self.0.is_empty() {
            "[not set]"
        } else {
            "[redacted]"
        })
    }
}

impl fmt::Display for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self, f)
    }
}
// ANCHOR_END: secret

// ANCHOR: config
/// Everything the server is told from outside. Unknown keys are refused, so a misspelt setting is an error
/// at start, not a default silently used.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// The database to connect to, with its password: a secret.
    pub database_url: Secret,
    /// Where to listen: 127.0.0.1 behind a proxy on the same machine, 0.0.0.0 in a container.
    pub addr: SocketAddr,
    /// The site folder cargo-leptos wrote: the browser's WebAssembly, JavaScript and CSS.
    pub site: PathBuf,
    /// Run the migrations at start (development), or only check them (production, chapter 21).
    pub migrate: bool,
    /// "text" for people, "json" for log collectors (chapter 7).
    pub log_format: LogFormat,
    /// How many database connections the server keeps open (chapter 23 tunes it).
    pub pool_size: u32,
    /// Where to send e-invoices, and the file with the key to sign them (Book 4, chapter 8). Without both, they
    /// wait in the outbox.
    pub einvoice_endpoint: Option<String>,
    pub einvoice_key: Option<PathBuf>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogFormat {
    Text,
    Json,
}

impl Default for Config {
    fn default() -> Config {
        Config {
            database_url: Secret::default(),
            addr: SocketAddr::from(([127, 0, 0, 1], 3000)),
            site: PathBuf::from("target/site"),
            migrate: true,
            log_format: LogFormat::Text,
            pool_size: 10,
            einvoice_endpoint: None,
            einvoice_key: None,
        }
    }
}
// ANCHOR_END: config

// ANCHOR: layers
/// The layers, lowest first: each one overrides the one before.
pub fn figment() -> Result<Figment, String> {
    let mut layers = Figment::from(Serialized::defaults(Config::default()));
    if let Ok(file) = std::env::var("BACK_OFFICE_CONFIG") {
        layers = layers.merge(Toml::file_exact(file));
    }
    layers = layers
        // BACK_OFFICE_ADDR, BACK_OFFICE_POOL_SIZE, … (the prefix is dropped, the rest lower-cased)
        .merge(
            Env::prefixed("BACK_OFFICE_")
                .ignore(&["CONFIG", "PASSWORD"])
                .profile(Profile::Default),
        )
        // The names Parts I–III used, and that every Postgres tool knows, still work.
        .merge(
            Env::raw()
                .only(&["DATABASE_URL", "LOG_FORMAT"])
                .profile(Profile::Default),
        );
    if let Some(url) = secret_file()? {
        layers = layers.merge(Serialized::default("database_url", url));
    }
    Ok(layers)
}

/// Secrets from files, which beat environment variables: a variable shows in `docker inspect`, in
/// /proc/<pid>/environ and in crash reports; a file can be mounted for this process alone. `DATABASE_URL_FILE`
/// names one (Docker's and Kubernetes's secrets are files); systemd's LoadCredential= puts one in
/// $CREDENTIALS_DIRECTORY. A file that's named but can't be read is an error, with the reason.
fn secret_file() -> Result<Option<Secret>, String> {
    let credential = std::env::var("CREDENTIALS_DIRECTORY")
        .ok()
        .map(|d| PathBuf::from(d).join("database_url"))
        .filter(|p| p.exists());
    let Some(path) = std::env::var("DATABASE_URL_FILE")
        .ok()
        .map(PathBuf::from)
        .or(credential)
    else {
        return Ok(None);
    };
    let text = std::fs::read_to_string(&path).map_err(|e| {
        format!(
            "configuration: can't read the database URL from {}: {e}",
            path.display()
        )
    })?;
    Ok(Some(Secret(text.trim().to_string())))
}

/// Reads and checks the configuration. The error names the setting and where its bad value came from.
pub fn load() -> Result<Config, Box<dyn std::error::Error>> {
    let config: Config = figment()?
        .extract()
        .map_err(|e| format!("configuration: {e}"))?;
    if config.database_url.expose().is_empty() {
        return Err(
            "configuration: set DATABASE_URL, or DATABASE_URL_FILE to a file that holds it".into(),
        );
    }
    if !(1..=100).contains(&config.pool_size) {
        return Err(format!(
            "configuration: pool_size is {}, use 1 to 100",
            config.pool_size
        )
        .into());
    }
    Ok(config)
}
// ANCHOR_END: layers

// ANCHOR: describe
/// Each setting, its value (secrets redacted) and the layer it came from: what `back-office config` prints.
pub fn describe() -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let layers = figment()?;
    let config = load()?;
    let secret_path = std::env::var("DATABASE_URL_FILE").ok();
    let source = |key: &str| match layers.find_metadata(key) {
        // The defaults and the secret file are figment's `Serialized` layers, named after Rust types: say what
        // they are instead.
        Some(m) if m.name.contains("config::Config") => "built-in default".to_string(),
        Some(m) if m.name.contains("config::Secret") => format!(
            "file {}",
            secret_path
                .clone()
                .unwrap_or_else(|| "$CREDENTIALS_DIRECTORY/database_url".into())
        ),
        Some(m) => m
            .source
            .as_ref()
            .map_or(m.name.to_string(), |s| format!("{} {s}", m.name)),
        None => String::new(),
    };
    let rows = [
        ("database_url", config.database_url.to_string()),
        ("addr", config.addr.to_string()),
        ("site", config.site.display().to_string()),
        ("migrate", config.migrate.to_string()),
        (
            "log_format",
            format!("{:?}", config.log_format).to_lowercase(),
        ),
        ("pool_size", config.pool_size.to_string()),
    ];
    Ok(rows
        .iter()
        .map(|(k, v)| format!("{k:<13} {v:<16} from {}", source(k)))
        .collect())
}
// ANCHOR_END: describe

#[cfg(test)]
mod tests {
    use super::*;

    // ANCHOR: tests
    #[test]
    fn secrets_never_print() {
        let s = Secret("postgres://app:hunter2@db/back_office".into());
        assert_eq!(format!("{s} {s:?}"), "[redacted] [redacted]");
        let c = Config {
            database_url: s,
            ..Config::default()
        };
        assert!(!format!("{c:?}").contains("hunter2"));
    }

    #[test]
    #[allow(clippy::result_large_err)] // figment's test harness returns its own large error type
    fn later_layers_win_and_bad_values_say_where() {
        figment::Jail::expect_with(|jail| {
            jail.create_file("office.toml", "addr = \"0.0.0.0:8000\"\npool_size = 4\n")?;
            jail.set_env("BACK_OFFICE_CONFIG", "office.toml");
            jail.set_env("BACK_OFFICE_POOL_SIZE", "6");
            // Not DATABASE_URL: the Jail sets variables for the whole process, and the database tests read that one.
            jail.set_env(
                "BACK_OFFICE_DATABASE_URL",
                "postgres://localhost/back_office",
            );
            let c = load().map_err(|e| e.to_string())?;
            assert_eq!((c.addr.port(), c.pool_size), (8000, 6)); // the file, then the environment
            jail.set_env("BACK_OFFICE_ADDR", "localhost:three");
            let error = load().unwrap_err().to_string();
            assert!(error.contains(r#"key "ADDR" in `BACK_OFFICE_`"#), "{error}");
            Ok(())
        });
    }
    // ANCHOR_END: tests
}
