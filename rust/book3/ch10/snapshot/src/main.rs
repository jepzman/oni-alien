// ANCHOR: main
#[cfg(feature = "ssr")]
use back_office::auth::{self, Role};
#[cfg(feature = "ssr")]
use back_office::{AppState, app, db};

/// `back-office` serves the API. Two commands set it up, since there's no sign-up page:
///   back-office add-staff <username> <cashier|manager|owner>   (password in BACK_OFFICE_PASSWORD)
///   back-office new-till-token <till name>                      (prints the token once)
#[cfg(feature = "ssr")]
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    back_office::telemetry::init_logging();
    let database = std::env::var("DATABASE_URL")
        .map_err(|_| "set DATABASE_URL, e.g. postgres://user:pass@localhost/back_office")?;
    let pool = db::open(&database).await?; // connects, migrates, seeds an empty catalogue
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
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
            axum::serve(listener, app(AppState { pool, metrics })).await?;
        }
        _ => {
            return Err(
                "usage: back-office [add-staff <username> <role> | new-till-token <name>]".into(),
            );
        }
    }
    Ok(())
}
// ANCHOR_END: main

// ANCHOR: browser_main
/// The web app's entry point, when trunk builds the crate for the browser (`--features csr`, chapter 10).
#[cfg(not(feature = "ssr"))]
fn main() {
    console_error_panic_hook::set_once(); // a panic shows its message in the browser's console
    leptos::mount::mount_to_body(back_office::web::App);
}
// ANCHOR_END: browser_main
