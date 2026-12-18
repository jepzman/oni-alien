//! The back office's web app: Leptos components (chapter 10), rendered to HTML by the server and then hydrated
//! in the browser (chapter 11). cargo-leptos builds both halves; server.rs serves them.
pub mod api;

use leptos::prelude::*;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::{SsrMode, path};
use pos_core::{Money, TaxRules};

use crate::catalogue::Product;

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
/// The whole app: one page for now (chapter 12 adds more routes).
#[component]
pub fn App() -> impl IntoView {
    view! {
        <header><h1>"Kape't Tinapay · back office"</h1></header>
        <Router>
            <main>
                <Routes fallback=|| view! { <p>"There's no such page."</p> }>
                    // Async: the server waits for the page's data and sends it whole, so the page works even
                    // before (or without) the WebAssembly; the default streams it out of order instead.
                    <Route path=path!("/") view=Home ssr=SsrMode::Async />
                </Routes>
            </main>
        </Router>
    }
}

/// The sign-in form until someone is signed in, then the catalogue.
#[component]
fn Home() -> impl IntoView {
    let sign_in = ServerAction::<api::SignIn>::new();
    // Who was signed in when the page was asked for: loaded while the server renders it.
    let me = Resource::new(|| (), |_| api::who_am_i());
    // Who has signed in since. A memo only notifies when its value changes, so a refused attempt (None again)
    // doesn't rebuild the form and empty it.
    let signed_in = Memo::new(move |_| sign_in.value().get().and_then(Result::ok));
    view! {
        <Suspense fallback=|| view! { <p>"Loading…"</p> }>
            {move || Suspend::new(async move {
                let already = me.await.ok();
                move || match signed_in.get().or_else(|| already.clone()) {
                    Some(who) => view! {
                        <p class="who">"Signed in as " {who.staff} " (" {who.role} ")"</p>
                        <Catalogue />
                    }.into_any(),
                    None => view! { <SignIn sign_in /> }.into_any(),
                }
            })}
        </Suspense>
    }
}
// ANCHOR_END: app

// ANCHOR: sign_in
/// Username and password, and the reason if the back office refused them.
#[component]
fn SignIn(sign_in: ServerAction<api::SignIn>) -> impl IntoView {
    let username = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    // The last attempt's result: Some(Err(…)) after a refusal.
    let refused = move || match sign_in.value().get() {
        Some(Err(e)) => Some(api::reason(e)),
        _ => None,
    };
    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default(); // the page handles it: no reload
        sign_in.dispatch(api::SignIn {
            username: username.get_untracked(),
            password: password.get_untracked(),
        });
    };
    view! {
        <form class="sign-in" on:submit=submit>
            <label>"Username" <input name="username" bind:value=username autocomplete="username" /></label>
            <label>"Password" <input name="password" type="password" bind:value=password
                autocomplete="current-password" /></label>
            <button type="submit" disabled=move || sign_in.pending().get()>"Sign in"</button>
            <Show when=move || refused().is_some()>
                <p class="refused" role="alert">{refused}</p>
            </Show>
        </form>
    }
}
// ANCHOR_END: sign_in

// ANCHOR: catalogue
/// The product list, searchable, with the selected product's VAT worked out by pos-core in the browser.
#[component]
fn Catalogue() -> impl IntoView {
    let search = RwSignal::new(String::new());
    // Loaded again whenever `search` changes. On the first request the server loads it while rendering, and the
    // browser receives the list inside the HTML instead of asking again.
    let products = Resource::new(move || search.get(), api::products);
    let selected = RwSignal::new(None::<Product>);
    view! {
        <section class="catalogue">
            <label>"Search " <input type="search" bind:value=search placeholder="part of a name" /></label>
            <Transition fallback=|| view! { <p>"Loading…"</p> }>
                {move || Suspend::new(async move {
                    match products.await {
                        Ok(list) if list.is_empty() => view! { <p>"No products match."</p> }.into_any(),
                        Ok(list) => view! { <ProductTable list selected /> }.into_any(),
                        Err(e) => view! { <p class="refused">{api::reason(e)}</p> }.into_any(),
                    }
                })}
            </Transition>
            <PriceCheck selected />
        </section>
    }
}

#[component]
fn ProductTable(list: Vec<Product>, selected: RwSignal<Option<Product>>) -> impl IntoView {
    view! {
        <table>
            <thead><tr><th>"Barcode"</th><th>"Name"</th><th class="num">"Price"</th><th>"VAT"</th></tr></thead>
            <tbody>
                <For each=move || list.clone() key=|p| p.barcode.clone() let(product)>
                    <ProductRow product selected />
                </For>
            </tbody>
        </table>
    }
}
/// One row; clicking it selects the product. `class:chosen` follows `selected` without redrawing the table.
#[component]
fn ProductRow(product: Product, selected: RwSignal<Option<Product>>) -> impl IntoView {
    let barcode = product.barcode.clone();
    let chosen = move || selected.with(|s| s.as_ref().is_some_and(|p| p.barcode == barcode));
    let choose = {
        let product = product.clone();
        move |_| selected.set(Some(product.clone()))
    };
    view! {
        <tr class:chosen=chosen on:click=choose>
            <td class="mono">{product.barcode}</td>
            <td>{product.name}</td>
            <td class="num">{product.price}</td>
            <td>{product.vat.to_string()}</td>
        </tr>
    }
}
// ANCHOR_END: catalogue

// ANCHOR: price_check
/// The same split as the till's receipt, from the same code: pos-core, compiled to WebAssembly.
#[component]
fn PriceCheck(selected: RwSignal<Option<Product>>) -> impl IntoView {
    // A memo: worked out once per change of `selected`, however many places read it.
    let breakdown = Memo::new(move |_| {
        let product = selected.get()?;
        let gross = Money::parse(&product.price).ok()?;
        let vat = match product.vat {
            'V' => TaxRules::philippines_2026().vat_in(gross),
            _ => Money::ZERO, // VAT-exempt and zero-rated sales carry no VAT
        };
        Some((product.name, gross, gross - vat, vat))
    });
    view! {
        <aside class="price-check" aria-live="polite">
            {move || match breakdown.get() {
                None => view! { <p>"Choose a product to see its VAT."</p> }.into_any(),
                Some((name, gross, net, vat)) => view! {
                    <p><strong>{name}</strong></p>
                    <p>"₱" {gross.to_string()} " = ₱" {net.to_string()} " + VAT ₱" {vat.to_string()}</p>
                }.into_any(),
            }}
        </aside>
    }
}
// ANCHOR_END: price_check
