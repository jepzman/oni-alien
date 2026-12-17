//! The reports page (chapter 17): a month's income statement and balance sheet, from the same functions the API
//! uses. The month is in the address (/reports?month=2026-12), chosen with a plain GET form, so the page works
//! and can be bookmarked without JavaScript.
use leptos::prelude::*;
use leptos_router::hooks::use_query_map;

use super::api;
use crate::reports::Row;

// ANCHOR: page
#[component]
pub fn ReportsPage() -> impl IntoView {
    let query = use_query_map();
    // No month in the address: the server picks the latest month with entries.
    let month = move || query.read().get("month").unwrap_or_default();
    let statements = Resource::new(month, api::statements);
    view! {
        <h2>"Reports"</h2>
        <Transition fallback=|| view! { <p>"Loading…"</p> }>
            {move || Suspend::new(async move {
                match statements.await {
                    Ok(s) => view! {
                        <form method="get" action="/reports" class="month-form">
                            <label>"Month " <input type="month" name="month" value=s.month /></label>
                            <button type="submit">"Show"</button>
                        </form>
                        <Income s=s.income />
                        <Balance s=s.balance />
                    }.into_any(),
                    Err(e) => view! { <p class="refused">{api::reason(e)}</p> }.into_any(),
                }
            })}
        </Transition>
    }
}

/// Rows of one section, then its total in bold.
fn section(
    title: &'static str,
    rows: Vec<Row>,
    total_label: &'static str,
    total: String,
) -> impl IntoView {
    view! {
        <tr class="section"><th colspan="2">{title}</th></tr>
        {rows
            .into_iter()
            .map(|r| view! { <tr><td>{r.code} " " {r.name}</td><td class="num">{r.amount}</td></tr> })
            .collect_view()}
        <tr class="total"><td>{total_label}</td><td class="num">{total}</td></tr>
    }
}

#[component]
fn Income(s: crate::reports::IncomeStatement) -> impl IntoView {
    view! {
        <table class="statement">
            <caption>"Income statement, " {s.from} " to " {s.to}</caption>
            {section("Sales", s.sales, "Net sales", s.net_sales)}
            {section("Cost of sales", s.cost_of_sales, "Gross profit", s.gross_profit)}
            {section("Expenses", s.expenses, "Net income", s.net_income)}
        </table>
    }
}

#[component]
fn Balance(s: crate::reports::BalanceSheet) -> impl IntoView {
    view! {
        <table class="statement">
            <caption>"Balance sheet at " {s.as_of}</caption>
            {section("Assets", s.assets, "Total assets", s.total_assets)}
            <tr class="section"><th colspan="2">"Liabilities"</th></tr>
            {s.liabilities
                .into_iter()
                .map(|r| view! { <tr><td>{r.code} " " {r.name}</td><td class="num">{r.amount}</td></tr> })
                .collect_view()}
            {section("Equity", s.equity, "Total liabilities and equity", s.total_liabilities_and_equity)}
        </table>
    }
}
// ANCHOR_END: page
