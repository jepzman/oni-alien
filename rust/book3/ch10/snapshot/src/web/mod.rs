//! The back office's web app (chapter 10): Leptos components, rendered in the browser. trunk builds it with
//! `--no-default-features --features csr` (see index.html and Trunk.toml), and main.rs mounts `App`.
pub mod api;

use leptos::prelude::*;
use leptos::task::spawn_local;
use pos_core::{Money, TaxRules};

use crate::catalogue::Product;
use api::Me;

// ANCHOR: app
/// The whole page: the sign-in form until someone is signed in, then the catalogue.
#[component]
pub fn App() -> impl IntoView {
    // Who is signed in. A signal: reading it inside the view subscribes that part of the page to it.
    let (me, set_me) = signal(None::<Me>);
    // A session cookie may already be there from earlier: ask once, when the page opens.
    spawn_local(async move {
        if let Ok(who) = api::me().await {
            set_me.set(Some(who));
        }
    });
    view! {
        <header><h1>"Kape't Tinapay · back office"</h1></header>
        <main>
            {move || match me.get() {
                None => view! { <SignIn on_signed_in=move |who| set_me.set(Some(who)) /> }.into_any(),
                Some(who) => view! {
                    <p class="who">"Signed in as " {who.staff} " (" {who.role} ")"</p>
                    <Catalogue />
                }.into_any(),
            }}
        </main>
    }
}
// ANCHOR_END: app

// ANCHOR: sign_in
/// Username and password, and the reason if the back office refused them.
#[component]
fn SignIn(#[prop(into)] on_signed_in: Callback<Me>) -> impl IntoView {
    let username = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let refused = RwSignal::new(None::<String>);
    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default(); // the page handles it: no reload
        let (u, p) = (username.get_untracked(), password.get_untracked());
        spawn_local(async move {
            match api::sign_in(&u, &p).await {
                Ok(who) => on_signed_in.run(who),
                Err(reason) => refused.set(Some(reason)),
            }
        });
    };
    view! {
        <form class="sign-in" on:submit=submit>
            <label>"Username" <input name="username" bind:value=username autocomplete="username" /></label>
            <label>"Password" <input name="password" type="password" bind:value=password
                autocomplete="current-password" /></label>
            <button type="submit">"Sign in"</button>
            <Show when=move || refused.get().is_some()>
                <p class="refused" role="alert">{move || refused.get()}</p>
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
    // Fetched again whenever `search` changes, because the closure reads it.
    let products = LocalResource::new(move || api::products(search.get()));
    let selected = RwSignal::new(None::<Product>);
    view! {
        <section class="catalogue">
            <label>"Search " <input type="search" bind:value=search placeholder="part of a name" /></label>
            <Transition fallback=|| view! { <p>"Loading…"</p> }>
                {move || Suspend::new(async move {
                    match products.await {
                        Ok(list) if list.is_empty() => view! { <p>"No products match."</p> }.into_any(),
                        Ok(list) => view! { <ProductTable list selected /> }.into_any(),
                        Err(reason) => view! { <p class="refused">{reason}</p> }.into_any(),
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
