//! The back office's web app: Leptos components (chapter 10), rendered to HTML by the server and then hydrated
//! in the browser (chapter 11), with pages, forms and shared state (chapter 12). cargo-leptos builds both halves;
//! server.rs serves them.
pub mod api;
mod pages;
mod reports;
mod session;

use leptos::prelude::*;
use leptos_router::components::{A, Route, Router, Routes};
use leptos_router::{SsrMode, path};

use pages::{Catalogue, NewProductPage, ProductPage};
use reports::ReportsPage;
use session::{Session, SignedIn};

// ANCHOR: shell
/// The HTML document around the app. Only the server renders it; the browser hydrates `App` inside `<body>`.
pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <title>"Back office · Kape't Tinapay"</title>
                <link rel="stylesheet" href="/pkg/back-office.css" />
                <AutoReload options=options.clone() />
                <HydrationScripts options />
            </head>
            <body>
                <App />
            </body>
        </html>
    }
}
// ANCHOR_END: shell

// ANCHOR: app
/// The whole app: the session every page shares, and one route per page.
#[component]
pub fn App() -> impl IntoView {
    // Made once for the whole app and put in its context: any component below can ask for it.
    provide_context(Session::new());
    view! {
        <Router>
            <header>
                <h1><A href="/">"Kape't Tinapay · back office"</A></h1>
            </header>
            <main>
                // Every page waits for its data on the server and arrives whole (chapter 11), and every page
                // needs a signed-in member of staff.
                <Routes fallback=|| view! { <p>"There's no such page."</p> }>
                    <Route path=path!("/") ssr=SsrMode::Async
                        view=|| view! { <SignedIn><Catalogue /></SignedIn> } />
                    <Route path=path!("/products/new") ssr=SsrMode::Async
                        view=|| view! { <SignedIn><NewProductPage /></SignedIn> } />
                    <Route path=path!("/products/:barcode") ssr=SsrMode::Async
                        view=|| view! { <SignedIn><ProductPage /></SignedIn> } />
                    <Route path=path!("/reports") ssr=SsrMode::Async
                        view=|| view! { <SignedIn><ReportsPage /></SignedIn> } />
                </Routes>
            </main>
        </Router>
    }
}
// ANCHOR_END: app
