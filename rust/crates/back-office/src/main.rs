// ANCHOR: main
#[cfg(feature = "ssr")]
use back_office::auth::{self, Role};
#[cfg(feature = "ssr")]
use back_office::{AppState, app, db, releases};

/// `back-office` serves the API, configured as `back-office config` shows (chapter 22). `back-office migrate` brings
/// the database up to date (chapter 21). Two commands set it up, since there's no sign-up page:
///   back-office add-staff <username> <cashier|manager|owner>   (password in BACK_OFFICE_PASSWORD)
///   back-office new-till-token <till name>                      (prints the token once)
#[cfg(feature = "ssr")]
#[tokio::main]
// ANCHOR: expect
#[expect(
    clippy::print_stderr,
    reason = "the one place the server reports an error to whoever started it"
)]
async fn main() {
    // Errors as sentences (Display), not as Rust structs (Debug), and a failing exit status (chapter 22).
    if let Err(error) = run().await {
        eprintln!("back-office: {error}");
        std::process::exit(1);
    }
}
// ANCHOR_END: expect

#[cfg(feature = "ssr")]
async fn run() -> Result<(), Box<dyn std::error::Error>> {
    use back_office::config::{self, LogFormat};
    let args: Vec<String> = std::env::args().skip(1).collect();
    // Chapter 22: what the server would run with, and where each setting came from; nothing is started.
    if args == ["config"] {
        config::describe()?
            .iter()
            .for_each(|line| println!("{line}"));
        return Ok(());
    }
    // ANCHOR: keygen
    // Book 4, chapter 8: a key to sign e-invoices with, in a file only its owner can read. The public half is
    // printed, for the receiving system.
    if let [command, file] = &args[..]
        && command == "einvoice-key"
    {
        let secret: [u8; 32] = rand::random();
        let key = ed25519_dalek::SigningKey::from_bytes(&secret);
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        std::io::Write::write_all(&mut options.open(file)?, hex::encode(secret).as_bytes())?;
        println!("{}", hex::encode(key.verifying_key().to_bytes()));
        return Ok(());
    }
    // ANCHOR_END: keygen
    let config = config::load()?;
    back_office::telemetry::init_logging(config.log_format == LogFormat::Json);
    tracing::info!(?config, "configuration"); // the database URL prints as [redacted]
    let url = config.database_url.expose();
    // Chapter 21: in production the server connects as a role that can't change the schema, and the owner runs
    // `back-office migrate` before each deploy. BACK_OFFICE_MIGRATE=false makes the server only check.
    let pool = if config.migrate || args.first().is_some_and(|a| a == "migrate") {
        db::open(url, config.pool_size).await? // connects, migrates, seeds an empty catalogue
    } else {
        db::connect_migrated(url, config.pool_size).await?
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
        // Book 4, chapter 12: the oldest till version that may post sales and refunds.
        ["min-till-version"] => match releases::minimum(&pool).await {
            Ok(minimum) => println!("{minimum}"),
            Err(failed) => return Err(failed.detail().into()),
        },
        ["min-till-version", version] | ["min-till-version", version, "--force"] => {
            let version = semver::Version::parse(version)?;
            let force = args.last().is_some_and(|a| a == "--force");
            match releases::set_minimum(&pool, &version, "command line", force).await {
                Ok(()) => {
                    println!("tills older than {version} may no longer post sales or refunds")
                }
                Err(refused) => {
                    println!("{}", refused.detail());
                    std::process::exit(1);
                }
            }
        }
        // Chapter 22: after the till has its new token, the old ones stop working.
        ["revoke-old-till-tokens", name] => {
            let revoked = auth::revoke_old_till_tokens(&pool, name).await?;
            println!("revoked {revoked} older token(s) of {name}");
        }
        [] => {
            let listener = tokio::net::TcpListener::bind(config.addr).await?;
            let address = config.addr;
            tracing::info!(%address, version = env!("CARGO_PKG_VERSION"), "back office listening");
            // Book 4, chapter 8: e-invoices go out only when both an endpoint and a key are configured.
            if let (Some(endpoint), Some(key)) = (&config.einvoice_endpoint, &config.einvoice_key) {
                let key = back_office::einvoice::read_key(key)?;
                tracing::info!(%endpoint, "sending e-invoices");
                tokio::spawn(back_office::einvoice::run(
                    pool.clone(),
                    endpoint.clone(),
                    key,
                ));
            }
            // ANCHOR: scheduler
            // Book 4, chapter 5: scheduled prices reach the back office's own products table once a minute.
            let scheduler = pool.clone();
            tokio::spawn(async move {
                let mut minute = tokio::time::interval(std::time::Duration::from_secs(60));
                loop {
                    minute.tick().await;
                    if let Err(error) = back_office::db::apply_scheduled_prices(&scheduler).await {
                        tracing::warn!(?error, "scheduled prices: not applied this time");
                    }
                }
            });
            // ANCHOR_END: scheduler
            let metrics = Some(back_office::telemetry::init_metrics());
            let state = AppState {
                pool: pool.clone(),
                metrics,
                site: config.site.clone(),
            };
            axum::serve(listener, app(state))
                .with_graceful_shutdown(shutdown_signal())
                .await?;
            pool.close().await; // let Postgres know, rather than dropping the connections
            tracing::info!("back office stopped");
        }
        _ => {
            return Err(
                "usage: back-office [config | migrate | add-staff <username> <role> | \
                        new-till-token <name> | revoke-old-till-tokens <name>]"
                    .into(),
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
