//! The pages: the catalogue (chapter 10), a product with its price form, and a form for a new product
//! (chapter 12). Every form checks as the manager types, with the same rules the server checks again.
use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::{use_navigate, use_params_map};
use pos_core::{Money, TaxRules};

use super::api::{self, Me};
use crate::catalogue::{FieldError, NewProduct, Product, Refused, parse_price, validate};

/// The VAT in a price, as the till works it out: none for VAT-exempt and zero-rated products.
fn vat_in(price: Money, vat: char) -> Money {
    match vat {
        'V' => TaxRules::philippines_2026().vat_in(price),
        _ => Money::ZERO,
    }
}

// ANCHOR: catalogue
/// The product list, searchable; each name links to the product's page.
#[component]
pub fn Catalogue() -> impl IntoView {
    let may_edit = expect_context::<Me>().may_edit(); // Me is provided by SignedIn
    let search = RwSignal::new(String::new());
    let products = Resource::new(move || search.get(), api::products);
    view! {
        <section class="catalogue">
            <div class="toolbar">
                <label>"Search " <input type="search" bind:value=search placeholder="part of a name" /></label>
                <span>
                    <A href="/reports">"Reports"</A>
                    <Show when=move || may_edit>
                        " · " <A href="/products/new">"New product"</A>
                    </Show>
                </span>
            </div>
            <Transition fallback=|| view! { <p>"Loading…"</p> }>
                {move || Suspend::new(async move {
                    match products.await {
                        Ok(list) if list.is_empty() => view! { <p>"No products match."</p> }.into_any(),
                        Ok(list) => view! { <ProductTable list /> }.into_any(),
                        Err(e) => view! { <p class="refused">{api::reason(e)}</p> }.into_any(),
                    }
                })}
            </Transition>
        </section>
    }
}

#[component]
fn ProductTable(list: Vec<Product>) -> impl IntoView {
    view! {
        <table>
            <thead><tr><th>"Barcode"</th><th>"Name"</th><th class="num">"Price"</th><th>"VAT"</th></tr></thead>
            <tbody>
                <For each=move || list.clone() key=|p| p.barcode.clone() let(p)>
                    <tr>
                        <td class="mono">{p.barcode.clone()}</td>
                        <td><A href=format!("/products/{}", p.barcode)>{p.name}</A></td>
                        <td class="num">{p.price}</td>
                        <td>{p.vat.to_string()}</td>
                    </tr>
                </For>
            </tbody>
        </table>
    }
}
// ANCHOR_END: catalogue

// ANCHOR: product_page
/// One product: its price split as on a receipt, and for managers a form to change it.
#[component]
pub fn ProductPage() -> impl IntoView {
    let may_edit = expect_context::<Me>().may_edit();
    let params = use_params_map();
    let barcode = move || params.read().get("barcode").unwrap_or_default();
    let set_price = ServerAction::<api::SetPrice>::new();
    // Loaded again when the barcode in the address changes, and after every price change.
    let product = Resource::new(
        move || (barcode(), set_price.version().get()),
        |(b, _)| api::find_product(b),
    );
    view! {
        <Transition fallback=|| view! { <p>"Loading…"</p> }>
            {move || Suspend::new(async move {
                match product.await {
                    Ok(p) => view! {
                        <h2>{p.name.clone()}</h2>
                        <PriceSplit price=Money::parse(&p.price).unwrap_or_default() vat=p.vat />
                        <Show when=move || may_edit>
                            <PriceForm barcode=p.barcode.clone() vat=p.vat set_price />
                        </Show>
                    }.into_any(),
                    Err(e) => view! { <p class="refused">{api::reason(e)}</p> }.into_any(),
                }
            })}
        </Transition>
        <p><A href="/">"Back to the catalogue"</A></p>
    }
}

#[component]
fn PriceSplit(price: Money, vat: char) -> impl IntoView {
    let tax = vat_in(price, vat);
    view! {
        <p class="price-check">"₱" {price.to_string()} " = ₱" {(price - tax).to_string()} " + VAT ₱"
            {tax.to_string()}</p>
    }
}
// ANCHOR_END: product_page

// ANCHOR: price_form
/// The new price, checked as it's typed with the server's own rule (`catalogue::parse_price`), and previewed.
#[component]
fn PriceForm(barcode: String, vat: char, set_price: ServerAction<api::SetPrice>) -> impl IntoView {
    let typed = RwSignal::new(String::new());
    let checked = Memo::new(move |_| parse_price(&typed.get()));
    let outcome = move || match set_price.value().get() {
        Some(Ok(p)) => Some(format!("Saved: ₱{} from now on.", p.price)),
        Some(Err(e)) => Some(api::reason(e)),
        None => None,
    };
    view! {
        <ActionForm action=set_price attr:class="price-form">
            <input type="hidden" name="barcode" value=barcode />
            <label>"New price " <input name="price" inputmode="decimal" autocomplete="off" required bind:value=typed />
            </label>
            // Disabled only for a problem the manager can see: rendered on the server, an empty form must still
            // be sendable when the page has no WebAssembly yet (`required` covers the empty field).
            <button type="submit" disabled=move || !typed.read().is_empty() && checked.read().is_err()>
                "Change price"
            </button>
            <p class="hint" aria-live="polite">
                {move || match (typed.read().is_empty(), checked.get()) {
                    (true, _) => String::new(),
                    (false, Ok(price)) => {
                        let tax = vat_in(price, vat);
                        format!("₱{price} = ₱{} + VAT ₱{tax}", price - tax)
                    }
                    (false, Err(e)) => format!("The price {}", e.message),
                }}
            </p>
            <p class="outcome" role="status">{outcome}</p>
        </ActionForm>
    }
}
// ANCHOR_END: price_form

// ANCHOR: new_product
/// A new product. `catalogue::validate`, the API's own check, runs on every change, so the manager sees every
/// problem before sending; the server runs it again, and also knows whether the barcode is taken.
#[component]
pub fn NewProductPage() -> impl IntoView {
    let may_edit = expect_context::<Me>().may_edit();
    let (barcode, name, price) = (
        RwSignal::new(String::new()),
        RwSignal::new(String::new()),
        RwSignal::new(String::new()),
    );
    let vat = RwSignal::new("V".to_string());
    let problems = Memo::new(move |_| {
        let new = NewProduct {
            barcode: barcode.get(),
            name: name.get(),
            price: price.get(),
            vat: vat.get().chars().next().unwrap_or(' '),
        };
        match validate(new) {
            Err(Refused::Invalid(errors)) => errors,
            _ => Vec::new(),
        }
    });
    // A field's problem is shown once something has been typed in it.
    let typed = move |field: &str| match field {
        "barcode" => !barcode.read().is_empty(),
        "name" => !name.read().is_empty(),
        "price" => !price.read().is_empty(),
        _ => true,
    };
    let shown = Memo::new(move |_| {
        let all = problems.get();
        all.into_iter()
            .filter(|e| typed(e.field))
            .collect::<Vec<FieldError>>()
    });
    let problem = move |field: &'static str| {
        move || {
            shown
                .read()
                .iter()
                .find(|e| e.field == field)
                .map(|e| e.message.clone())
        }
    };
    let add = ServerAction::<api::AddProduct>::new();
    // After a product is added, go to its page.
    let navigate = use_navigate();
    Effect::new(move || {
        if let Some(Ok(p)) = add.value().get() {
            navigate(&format!("/products/{}", p.barcode), Default::default());
        }
    });
    let refused = move || match add.value().get() {
        Some(Err(e)) => Some(api::reason(e)),
        _ => None,
    };
    view! {
        <h2>"New product"</h2>
        <Show when=move || may_edit fallback=|| view! { <p>"Only a manager can add products."</p> }>
            <ActionForm action=add attr:class="product-form">
                <label>"Barcode" <input name="barcode" inputmode="numeric" required bind:value=barcode /></label>
                <p class="refused">{problem("barcode")}</p>
                <label>"Name" <input name="name" required bind:value=name /></label>
                <p class="refused">{problem("name")}</p>
                <label>"Price" <input name="price" inputmode="decimal" required bind:value=price /></label>
                <p class="refused">{problem("price")}</p>
                <label>"VAT "
                    <select name="vat" on:change=move |ev| vat.set(event_target_value(&ev))>
                        <option value="V">"V · VATable"</option>
                        <option value="E">"E · VAT-exempt"</option>
                        <option value="Z">"Z · zero-rated"</option>
                    </select>
                </label>
                <button type="submit" disabled=move || !shown.read().is_empty()>"Add product"</button>
                <p class="refused" role="alert">{refused}</p>
            </ActionForm>
        </Show>
    }
}
// ANCHOR_END: new_product
