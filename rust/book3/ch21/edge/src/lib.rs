//! Book 3, chapter 21: the price check of chapters 9 and 13, as a Cloudflare Worker. It runs in Cloudflare's data
//! centres near the customer, starts in milliseconds, and needs no server or database: only pos-core's rules.
//!   GET /vat?price=395&vat=V  →  {"gross":"395.00","net":"352.68","vat":"42.32"}
use pos_core::{Money, TaxRules};
use worker::*;

// ANCHOR: worker
#[event(fetch)]
async fn fetch(req: Request, _env: Env, _ctx: Context) -> Result<Response> {
    match (req.method(), req.path().as_str()) {
        (Method::Get, "/vat") => vat(&req.url()?),
        _ => Response::error("not found: try /vat?price=395&vat=V", 404),
    }
}

/// The price split as the till prints it, by pos-core: VAT is 12/112 of a VATable price.
fn vat(url: &Url) -> Result<Response> {
    let param = |name| {
        url.query_pairs()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.into_owned())
    };
    let Some(price) = param("price")
        .and_then(|p| Money::parse(&p).ok())
        .filter(|m| *m >= Money::ZERO)
    else {
        return Response::error("price must be an amount like 395 or 1,120.50", 400);
    };
    let vat = match param("vat").as_deref().unwrap_or("V") {
        "V" => TaxRules::philippines_2026().vat_in(price),
        "E" | "Z" => Money::ZERO,
        _ => return Response::error("vat must be V, E or Z", 400),
    };
    let body = serde_json::json!({
        "gross": price.to_string(),
        "net": (price - vat).to_string(),
        "vat": vat.to_string(),
    });
    let mut response = Response::from_json(&body)?;
    // The answer depends only on the address: Cloudflare's cache and browsers may keep it for a day.
    response
        .headers_mut()
        .set("cache-control", "public, max-age=86400")?;
    Ok(response)
}
// ANCHOR_END: worker
