// ANCHOR: main
#[cfg(feature = "ssr")]
use back_office::auth::{self, Role};
#[cfg(feature = "ssr")]
use back_office::{AppState, app, db};

/// `back-office` serves the API. `back-office migrate` brings the database up to date (chapter 21). Two commands
/// set it up, since there's no sign-up page:
///   back-office add-staff <username> <cashier|manager|owner>   (password in BACK_OFFICE_PASSWORD)
///   back-office new-till-token <till name>                      (prints the token once)
#[cfg(feature = "ssr")]
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    back_office::telemetry::init_logging();
    let database = std::env::var("DATABASE_URL")
        .map_err(|_| "set DATABASE_URL, e.g. postgres://user:pass@localhost/back_office")?;
    let args: Vec<String> = std::env::args().skip(1).collect();
    // Chapter 21: in production the server connects as a role that can't change the schema, and the owner runs
    // `back-office migrate` before each deploy. BACK_OFFICE_MIGRATE=false makes the server only check.
    let migrate = std::env::var("BACK_OFFICE_MIGRATE").map_or(true, |v| v != "false");
    let pool = if migrate || args.first().is_some_and(|a| a == "migrate") {
        db::open(&database).await? // connects, migrates, seeds an empty catalogue
    } else {
        db::connect_migrated(&database).await?
    };
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["migrate"] => println!("the database is up to date"),
        ["add-staff", username, role] => {
            let role = Role::parse(role).ok_or("the role is cashier, manager or owner")?;
            // From the environment, not the command line: arguments show up in `ps` and in shell history.
            let password =
                std::env::var("BACK_OFFICE_PASSWORD").map_err(|_| "set BACK_OFFICE_PASSWORD")?;
            if password.chars().count() < 12 {
                return Err("use a password of at least 12 characters".into());
            }
            auth::add_staff(&pool, username, &password, role).await?;
            println!("added {username} ({role:?})");
        }
        ["new-till-token", name] => println!("{}", auth::new_till_token(&pool, name).await?),
        [] => {
            let address =
                std::env::var("BACK_OFFICE_ADDR").unwrap_or_else(|_| "127.0.0.1:3000".into());
            let listener = tokio::net::TcpListener::bind(&address).await?;
            tracing::info!(%address, version = env!("CARGO_PKG_VERSION"), "back office listening");
            let metrics = Some(back_office::telemetry::init_metrics());
            axum::serve(
                listener,
                app(AppState {
                    pool: pool.clone(),
                    metrics,
                }),
            )
            .with_graceful_shutdown(shutdown_signal())
            .await?;
            pool.close().await; // let Postgres know, rather than dropping the connections
            tracing::info!("back office stopped");
        }
        _ => {
            return Err(
                "usage: back-office [migrate | add-staff <username> <role> | new-till-token <name>]".into(),
            );
        }
    }
    Ok(())
}
// ANCHOR_END: main

// ANCHOR: shutdown
/// Resolves on Ctrl-C or SIGTERM, which is how a container platform, systemd or Kubernetes asks a process to stop
/// (chapter 20). The server then stops accepting connections and finishes the requests in flight; a till's sale
/// that was being posted completes instead of being cut off.
#[cfg(feature = "ssr")]
async fn shutdown_signal() {
    let ctrl_c = async { tokio::signal::ctrl_c().await.expect("Ctrl-C handler") };
    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("SIGTERM handler")
            .recv()
            .await;
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
    tracing::info!("shutting down: finishing the requests in flight");
}
// ANCHOR_END: shutdown

/// With `hydrate` the crate's library is the browser half, and this binary has nothing to do.
#[cfg(not(feature = "ssr"))]
fn main() {}
