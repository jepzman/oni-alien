//! The server half of the back office: the Axum app the tills, the owner and the accountant talk to, and from
//! chapter 11 the web app's pages and server functions. Compiled only with the `ssr` feature (the default); the
//! browser build of the crate leaves it out.
use crate::auth::{self, Caller, Role, SESSION_COOKIE};
use crate::{
    audit, books, catalogue, db, errors, field, inventory, ledger, posting, reports, review, taxes,
    telemetry,
};
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use axum_extra::extract::cookie::{Cookie, CookieJar};
use catalogue::{NewProduct, Product, Refused, validate};
use errors::{ApiError, AppJson};
use serde::Deserialize;
use sqlx::PgPool;
use tower_http::request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer};
use tower_http::trace::{DefaultOnResponse, TraceLayer};

use leptos::prelude::{LeptosOptions, provide_context};
use leptos_axum::{LeptosRoutes, generate_route_list};
use tower_http::services::ServeDir;

// ANCHOR: state
/// What every handler shares: a pool of database connections. The pool is already shared and thread-safe, so the
/// state needs no `Arc` or lock of its own (chapter 2's `RwLock` is gone).
#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    /// Renders `/metrics`; None in tests, which don't install the process-wide recorder.
    pub metrics: Option<metrics_exporter_prometheus::PrometheusHandle>,
    /// The site folder cargo-leptos wrote (chapter 11), from the configuration (chapter 22).
    pub site: std::path::PathBuf,
}
// ANCHOR_END: state

// ANCHOR: router
/// The whole API, under `/v1`: every route and its handler. Any other path goes to the web app (chapter 11).
pub fn app(state: AppState) -> Router {
    let v1 = Router::new()
        .route("/products", get(list_products).post(add_product))
        .route("/products/{barcode}", get(get_product))
        .route("/products/{barcode}/price", put(set_price))
        // Book 4, chapter 5: the tills' catalogue feed, and prices scheduled ahead.
        .route("/products/{barcode}/scheduled-prices", post(schedule_price))
        .route("/catalogue/changes", get(catalogue_changes))
        // Book 4, chapter 6: what a person should look at, and their decisions.
        .route("/review", get(review))
        .route("/review/{id}/resolve", post(resolve))
        // Book 4, chapter 7: the tills in the field.
        .route("/heartbeats", post(heartbeat))
        .route("/crash-reports", post(crash_report))
        .route("/tills", get(tills))
        .route("/sign-in", post(sign_in))
        .route("/sign-out", post(sign_out))
        .route("/me", get(me))
        // The books (chapter 14): reading needs a manager, posting the owner.
        .route("/accounts", get(list_accounts))
        .route("/journal", get(list_journal).post(post_entry))
        .route("/journal/{id}", get(get_entry))
        .route("/journal/{id}/reverse", post(reverse_entry))
        .route("/balances", get(balances))
        // The tills' documents (chapter 15): sales and refunds from tills, counts and settlements from managers.
        .route("/sales", post(post_sale))
        .route("/refunds", post(post_refund))
        .route("/cash-counts", post(post_cash_count))
        .route("/card-settlements", post(post_settlement))
        // Inventory (chapter 16): managers receive and count stock.
        .route("/stock", get(stock_levels))
        .route("/stock/receipts", post(receive_stock))
        .route("/stock/counts", post(count_stock))
        // Statements and closing (chapter 17).
        .route("/reports/trial-balance", get(trial_balance))
        .route("/reports/income-statement", get(income_statement))
        .route("/reports/balance-sheet", get(balance_sheet))
        .route("/periods", get(closed_periods))
        .route("/periods/{month}/close", post(close_period))
        // Tax returns data (chapter 18).
        .route("/tax/vat-return", get(vat_return))
        .route("/tax/percentage-tax", get(percentage_tax))
        .route("/tax/summary-list-of-sales", get(summary_list_of_sales))
        .route(
            "/tax/certificates",
            get(list_certificates).post(record_certificate),
        )
        // Books of accounts and the audit trail (chapter 19).
        .route("/books/{book}", get(book_csv))
        .route("/audit", get(audit_trail))
        .route("/audit/verify", get(verify_audit))
        // After routing, so the middleware can see which route matched (chapter 7).
        .route_layer(axum::middleware::from_fn(telemetry::record));
    Router::new()
        .nest("/v1", v1)
        .route("/health", get(health))
        .route("/metrics", get(metrics))
        .fallback_service(web_app(&state))
        .layer(
            // ANCHOR: layers
            // Every request gets an id (kept from an `x-request-id` header if the caller sent one, so a request
            // can be followed from a till to the server), a span holding it, and a log line when it's answered.
            tower::ServiceBuilder::new()
                .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid))
                .layer(
                    TraceLayer::new_for_http()
                        .make_span_with(|request: &axum::http::Request<_>| {
                            let id = request
                                .headers()
                                .get("x-request-id")
                                .and_then(|v| v.to_str().ok());
                            let (method, path) = (request.method(), request.uri().path());
                            tracing::info_span!("request", id = id.unwrap_or("-"), %method, path)
                        })
                        .on_response(DefaultOnResponse::new().level(tracing::Level::INFO)),
                )
                .layer(PropagateRequestIdLayer::x_request_id()),
            // ANCHOR_END: layers
        )
        .with_state(state)
}

// ANCHOR: health
/// For a load balancer or monitor: 200 if the database answers, 503 if not.
async fn health(State(state): State<AppState>) -> (StatusCode, [(&'static str, &'static str); 1]) {
    // Which build answered, so a deploy can tell the new release from the old one (chapter 24).
    let version = [("back-office-version", VERSION)];
    match sqlx::query("SELECT 1").execute(&state.pool).await {
        Ok(_) => (StatusCode::OK, version),
        Err(error) => {
            tracing::error!(%error, "health check: the database didn't answer");
            (StatusCode::SERVICE_UNAVAILABLE, version)
        }
    }
}

// ANCHOR: version
/// The commit this binary was built from: CI passes it to the image build as `BACK_OFFICE_COMMIT` (chapter 24).
/// A local build says "dev".
pub const VERSION: &str = match option_env!("BACK_OFFICE_COMMIT") {
    Some(commit) => commit,
    None => "dev",
};
// ANCHOR_END: version

/// Metrics in Prometheus's text format, for a scraper on the internal network (chapter 21 keeps it off the internet).
async fn metrics(State(state): State<AppState>) -> Result<String, ApiError> {
    state
        .metrics
        .as_ref()
        .map(|m| m.render())
        .ok_or_else(|| ApiError::NotFound("metrics are off".into()))
}
// ANCHOR_END: health
// ANCHOR_END: router

// ANCHOR: web_app
/// Where cargo-leptos put the browser's files (`target/site/pkg`), and the names the pages use for them. The
/// server may run from anywhere: the configuration's `site` says where the site folder is.
fn site(root: &std::path::Path) -> LeptosOptions {
    let root = root.display().to_string();
    LeptosOptions::builder()
        .output_name("back-office")
        .site_root(root)
        .site_pkg_dir("pkg")
        .build()
}

/// The web app: each page rendered to HTML, the server functions under `/api`, and the browser's files under
/// `/pkg`. Server functions find the pool and the caller through the `AppState` put in their context.
fn web_app(state: &AppState) -> Router {
    let options = site(&state.site);
    let pkg = format!("{}/{}", options.site_root, options.site_pkg_dir);
    let context = {
        let state = state.clone();
        move || provide_context(state.clone())
    };
    let shell = {
        let options = options.clone();
        move || crate::web::shell(options.clone())
    };
    Router::new()
        .leptos_routes_with_context(
            &options,
            generate_route_list(crate::web::App),
            context,
            shell,
        )
        .nest_service("/pkg", ServeDir::new(pkg))
        .fallback(|| async { ApiError::NotFound("no such page or endpoint".into()) })
        .with_state(options)
}
// ANCHOR_END: web_app

/// `?q=coffee&page=2`: both optional.
#[derive(Debug, Deserialize)]
pub struct ListQuery {
    q: Option<String>,
    #[serde(default = "first_page")]
    page: i64,
}

fn first_page() -> i64 {
    1
}

// ANCHOR: handlers
type Answer<T> = Result<T, ApiError>;

// Reading needs a caller, any till or staff member: the `Caller` argument answers 401 without one.
async fn list_products(
    _caller: Caller,
    State(state): State<AppState>,
    Query(query): Query<ListQuery>,
) -> Answer<Json<Vec<Product>>> {
    Ok(Json(
        db::list(&state.pool, query.q.as_deref(), query.page, 20).await?,
    ))
}

async fn get_product(
    _caller: Caller,
    State(state): State<AppState>,
    Path(barcode): Path<String>,
) -> Answer<Json<Product>> {
    let product = db::get(&state.pool, &barcode).await?;
    product
        .map(Json)
        .ok_or_else(|| Refused::NoSuchProduct(barcode).into())
}

// Changing the catalogue needs a manager or the owner.
async fn add_product(
    caller: Caller,
    State(state): State<AppState>,
    AppJson(new): AppJson<NewProduct>,
) -> Answer<(StatusCode, Json<Product>)> {
    caller.require(Role::Manager)?;
    let valid = validate(new)?;
    Ok((
        StatusCode::CREATED,
        Json(db::insert(&state.pool, valid, &caller.name()).await?),
    ))
}

#[derive(Debug, Deserialize)]
pub struct NewPrice {
    price: String,
}

// ANCHOR: feed_handlers
/// `?after=41`: the changes after the 41st, oldest first, 100 at a time. Anyone signed in, and every till.
#[derive(Debug, Deserialize)]
pub struct FeedQuery {
    #[serde(default)]
    after: i64,
}

async fn catalogue_changes(
    _caller: Caller,
    State(state): State<AppState>,
    Query(query): Query<FeedQuery>,
) -> Answer<Json<pos_protocol::CatalogueChanges>> {
    let changes = db::catalogue_changes(&state.pool, query.after, 100).await?;
    Ok(Json(pos_protocol::CatalogueChanges { changes }))
}

#[derive(Debug, Deserialize)]
pub struct ScheduledPrice {
    price: String,
    from: String,
}

/// A price from a later time: 201 with the feed entry the tills will receive.
async fn schedule_price(
    caller: Caller,
    State(state): State<AppState>,
    Path(barcode): Path<String>,
    AppJson(body): AppJson<ScheduledPrice>,
) -> Answer<(StatusCode, Json<pos_protocol::CatalogueChange>)> {
    caller.require(Role::Manager)?;
    let change = db::schedule_price(
        &state.pool,
        &barcode,
        &body.price,
        &body.from,
        &caller.name(),
    )
    .await?;
    Ok((StatusCode::CREATED, Json(change)))
}
// ANCHOR_END: feed_handlers

async fn set_price(
    caller: Caller,
    State(state): State<AppState>,
    Path(barcode): Path<String>,
    AppJson(body): AppJson<NewPrice>,
) -> Answer<Json<Product>> {
    caller.require(Role::Manager)?;
    Ok(Json(
        db::set_price(&state.pool, &barcode, &body.price, &caller.name()).await?,
    ))
}
// ANCHOR_END: handlers

// ANCHOR: ledger_handlers
/// `?from=2026-12-01&to=2026-12-31`, `?as_of=2026-12-31`: all optional.
#[derive(Debug, Deserialize)]
pub struct Period {
    from: Option<String>,
    to: Option<String>,
    as_of: Option<String>,
}

impl Period {
    fn date(
        text: &Option<String>,
        field: &'static str,
    ) -> Result<Option<pos_core::Date>, ApiError> {
        match text {
            None => Ok(None),
            Some(t) => ledger::parse_date(t).map(Some).ok_or_else(|| {
                ApiError::Invalid(vec![catalogue::FieldError {
                    field,
                    message: format!("{t:?} is not a date like 2026-12-31"),
                }])
            }),
        }
    }
}

async fn list_accounts(
    caller: Caller,
    State(state): State<AppState>,
) -> Answer<Json<Vec<ledger::Account>>> {
    caller.require(Role::Manager)?;
    Ok(Json(ledger::accounts(&state.pool).await?))
}

async fn list_journal(
    caller: Caller,
    State(state): State<AppState>,
    Query(period): Query<Period>,
) -> Answer<Json<Vec<ledger::Entry>>> {
    caller.require(Role::Manager)?;
    let (from, to) = (
        Period::date(&period.from, "from")?,
        Period::date(&period.to, "to")?,
    );
    Ok(Json(ledger::entries(&state.pool, None, from, to).await?))
}

async fn get_entry(
    caller: Caller,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Answer<Json<ledger::Entry>> {
    caller.require(Role::Manager)?;
    let entry = ledger::get(&state.pool, id).await?;
    entry
        .map(Json)
        .ok_or_else(|| Refused::NoSuchEntry(id).into())
}

async fn post_entry(
    caller: Caller,
    State(state): State<AppState>,
    AppJson(new): AppJson<ledger::NewEntry>,
) -> Answer<(StatusCode, Json<ledger::Entry>)> {
    caller.require(Role::Owner)?;
    let valid = ledger::check(new)?;
    let entry = ledger::post(&state.pool, &valid, &caller.name()).await?;
    tracing::info!(entry = entry.id, by = %caller.name(), "journal entry posted");
    Ok((StatusCode::CREATED, Json(entry)))
}

#[derive(Debug, Deserialize)]
pub struct ReverseOn {
    date: String,
}

async fn reverse_entry(
    caller: Caller,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    AppJson(body): AppJson<ReverseOn>,
) -> Answer<(StatusCode, Json<ledger::Entry>)> {
    caller.require(Role::Owner)?;
    let date = Period::date(&Some(body.date), "date")?.expect("given");
    let entry = ledger::reverse(&state.pool, id, date, &caller.name()).await?;
    tracing::info!(entry = entry.id, reverses = id, by = %caller.name(), "journal entry reversed");
    Ok((StatusCode::CREATED, Json(entry)))
}

async fn balances(
    caller: Caller,
    State(state): State<AppState>,
    Query(period): Query<Period>,
) -> Answer<Json<Vec<ledger::Balance>>> {
    caller.require(Role::Manager)?;
    let as_of = Period::date(&period.as_of, "as_of")?;
    Ok(Json(ledger::balances(&state.pool, as_of).await?))
}
// ANCHOR_END: ledger_handlers

// ANCHOR: posting_handlers
/// Only a till sends its own documents, under the name its token was issued for.
fn till_name(caller: &Caller) -> Result<&str, ApiError> {
    match caller {
        Caller::Till { name } => Ok(name),
        Caller::Staff { .. } => Err(ApiError::Forbidden(
            "only a till sends its sales and refunds".into(),
        )),
    }
}

// ANCHOR: current_till
/// Sales and refunds only from a till at least as new as the minimum (Book 4, chapter 12). Heartbeats, crash reports
/// and the catalogue stay open to older tills: the field view must still see them, to know which need updating.
async fn current_till(state: &AppState, headers: &HeaderMap) -> Result<(), ApiError> {
    let minimum = crate::releases::minimum(&state.pool).await?;
    let sent = headers
        .get(crate::releases::TILL_VERSION)
        .and_then(|v| v.to_str().ok());
    crate::releases::check(&minimum, sent)
}
// ANCHOR_END: current_till

// ANCHOR: refused
/// A till's document the back office refused because of what it says (409, 422): kept for the review list as
/// well (Book 4, chapter 6). In the background, so the till gets its answer at once; a failure to keep it is logged.
fn refused(
    state: &AppState,
    till: &str,
    kind: &'static str,
    number: u64,
    body: &str,
    failure: db::Failure,
) -> ApiError {
    let error = ApiError::from(failure);
    let status = error.status().as_u16();
    if matches!(status, 409 | 422) {
        let (pool, till, body, problem) = (
            state.pool.clone(),
            till.to_string(),
            body.to_string(),
            error.detail(),
        );
        tokio::spawn(async move {
            if let Err(e) =
                review::record_refusal(&pool, &till, kind, number, &body, status, &problem).await
            {
                tracing::error!(
                    ?e,
                    till,
                    kind,
                    number,
                    "a refused document wasn't kept for review"
                );
            }
        });
    }
    error
}
// ANCHOR_END: refused

// ANCHOR: field_handlers
/// A till's heartbeat. Tills only: a person has no heartbeat.
async fn heartbeat(
    caller: Caller,
    State(state): State<AppState>,
    AppJson(beat): AppJson<pos_protocol::Heartbeat>,
) -> Answer<StatusCode> {
    let till = till_name(&caller)?;
    field::heartbeat(&state.pool, till, &beat).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn crash_report(
    caller: Caller,
    State(state): State<AppState>,
    AppJson(report): AppJson<pos_protocol::CrashReport>,
) -> Answer<StatusCode> {
    let till = till_name(&caller)?;
    field::crash_report(&state.pool, till, &report).await?;
    tracing::warn!(till, version = %report.version, "a till sent a crash report");
    Ok(StatusCode::CREATED)
}

async fn tills(
    caller: Caller,
    State(state): State<AppState>,
) -> Answer<Json<Vec<field::TillHealth>>> {
    caller.require(Role::Manager)?;
    Ok(Json(field::fleet(&state.pool).await?))
}
// ANCHOR_END: field_handlers

// ANCHOR: review_handlers
async fn review(
    caller: Caller,
    State(state): State<AppState>,
) -> Answer<Json<Vec<review::TillReview>>> {
    caller.require(Role::Manager)?;
    Ok(Json(review::review(&state.pool).await?))
}

#[derive(Debug, Deserialize)]
pub struct Resolution {
    note: String,
}

async fn resolve(
    caller: Caller,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    AppJson(body): AppJson<Resolution>,
) -> Answer<StatusCode> {
    caller.require(Role::Manager)?;
    if body.note.trim().is_empty() {
        return Err(ApiError::Invalid(vec![catalogue::FieldError {
            field: "note",
            message: "say what was decided".into(),
        }]));
    }
    match review::resolve(&state.pool, id, &body.note, &caller.name()).await? {
        true => Ok(StatusCode::NO_CONTENT),
        false => Err(ApiError::NotFound(format!(
            "there is no unresolved refusal {id}"
        ))),
    }
}
// ANCHOR_END: review_handlers

/// 201 when this request posted the document, 200 when it had been posted already.
fn created(posting: posting::Posting) -> (StatusCode, Json<pos_protocol::Posted>) {
    let status = if posting.new {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    (status, Json(posting.posted))
}

async fn post_sale(
    caller: Caller,
    State(state): State<AppState>,
    headers: HeaderMap,
    AppJson(sale): AppJson<posting::Sale>,
) -> Answer<(StatusCode, Json<pos_protocol::Posted>)> {
    let till = till_name(&caller)?;
    current_till(&state, &headers).await?;
    let (number, body) = (
        sale.invoice,
        serde_json::to_string(&sale).expect("a sale serializes"),
    );
    let posting = posting::post_sale(&state.pool, till, sale)
        .await
        .map_err(|failure| refused(&state, till, "sale", number, &body, failure))?;
    tracing::info!(
        till,
        invoice = posting.posted.number,
        entry = posting.posted.entry,
        new = posting.new,
        "sale posted"
    );
    Ok(created(posting))
}

async fn post_refund(
    caller: Caller,
    State(state): State<AppState>,
    headers: HeaderMap,
    AppJson(refund): AppJson<posting::Refund>,
) -> Answer<(StatusCode, Json<pos_protocol::Posted>)> {
    let till = till_name(&caller)?;
    current_till(&state, &headers).await?;
    let (number, body) = (
        refund.memo,
        serde_json::to_string(&refund).expect("a refund serializes"),
    );
    let posting = posting::post_refund(&state.pool, till, refund)
        .await
        .map_err(|failure| refused(&state, till, "refund", number, &body, failure))?;
    tracing::info!(
        till,
        memo = posting.posted.number,
        entry = posting.posted.entry,
        new = posting.new,
        "refund posted"
    );
    Ok(created(posting))
}

async fn post_cash_count(
    caller: Caller,
    State(state): State<AppState>,
    AppJson(count): AppJson<posting::CashCount>,
) -> Answer<(StatusCode, Json<posting::Counted>)> {
    caller.require(Role::Manager)?;
    let counted = posting::post_cash_count(&state.pool, count, &caller.name()).await?;
    Ok((StatusCode::CREATED, Json(counted)))
}

async fn post_settlement(
    caller: Caller,
    State(state): State<AppState>,
    AppJson(settlement): AppJson<posting::CardSettlement>,
) -> Answer<(StatusCode, Json<ledger::Entry>)> {
    caller.require(Role::Manager)?;
    let entry = posting::post_settlement(&state.pool, settlement, &caller.name()).await?;
    Ok((StatusCode::CREATED, Json(entry)))
}
// ANCHOR_END: posting_handlers

// ANCHOR: stock_handlers
async fn stock_levels(
    caller: Caller,
    State(state): State<AppState>,
) -> Answer<Json<Vec<inventory::Level>>> {
    caller.require(Role::Manager)?;
    Ok(Json(inventory::levels(&state.pool).await?))
}

async fn receive_stock(
    caller: Caller,
    State(state): State<AppState>,
    AppJson(receipt): AppJson<inventory::Receipt>,
) -> Answer<(StatusCode, Json<ledger::Entry>)> {
    caller.require(Role::Manager)?;
    Ok((
        StatusCode::CREATED,
        Json(inventory::receive(&state.pool, receipt, &caller.name()).await?),
    ))
}

/// 201 with the correcting entry, or 204 when the count matched the books.
async fn count_stock(
    caller: Caller,
    State(state): State<AppState>,
    AppJson(count): AppJson<inventory::Count>,
) -> Answer<axum::response::Response> {
    use axum::response::IntoResponse;
    caller.require(Role::Manager)?;
    Ok(
        match inventory::count(&state.pool, count, &caller.name()).await? {
            Some(entry) => (StatusCode::CREATED, Json(entry)).into_response(),
            None => StatusCode::NO_CONTENT.into_response(),
        },
    )
}
// ANCHOR_END: stock_handlers

// ANCHOR: report_handlers
fn required(date: Option<pos_core::Date>, field: &'static str) -> Result<pos_core::Date, ApiError> {
    date.ok_or_else(|| {
        ApiError::Invalid(vec![catalogue::FieldError {
            field,
            message: "is required, like 2026-12-31".into(),
        }])
    })
}

async fn trial_balance(
    caller: Caller,
    State(state): State<AppState>,
    Query(period): Query<Period>,
) -> Answer<Json<reports::TrialBalance>> {
    caller.require(Role::Manager)?;
    let as_of = required(Period::date(&period.as_of, "as_of")?, "as_of")?;
    Ok(Json(reports::trial_balance(&state.pool, as_of).await?))
}

async fn income_statement(
    caller: Caller,
    State(state): State<AppState>,
    Query(period): Query<Period>,
) -> Answer<Json<reports::IncomeStatement>> {
    caller.require(Role::Manager)?;
    let from = required(Period::date(&period.from, "from")?, "from")?;
    let to = required(Period::date(&period.to, "to")?, "to")?;
    Ok(Json(
        reports::income_statement(&state.pool, from, to).await?,
    ))
}

async fn balance_sheet(
    caller: Caller,
    State(state): State<AppState>,
    Query(period): Query<Period>,
) -> Answer<Json<reports::BalanceSheet>> {
    caller.require(Role::Manager)?;
    let as_of = required(Period::date(&period.as_of, "as_of")?, "as_of")?;
    Ok(Json(reports::balance_sheet(&state.pool, as_of).await?))
}

async fn closed_periods(
    caller: Caller,
    State(state): State<AppState>,
) -> Answer<Json<Vec<reports::ClosedPeriod>>> {
    caller.require(Role::Manager)?;
    Ok(Json(reports::closed(&state.pool).await?))
}

/// Closing is final, so only the owner closes a month.
async fn close_period(
    caller: Caller,
    State(state): State<AppState>,
    Path(month): Path<String>,
) -> Answer<(StatusCode, Json<reports::ClosedPeriod>)> {
    caller.require(Role::Owner)?;
    let closed = reports::close(&state.pool, &month, &caller.name()).await?;
    tracing::info!(month = %closed.month, by = %caller.name(), "period closed");
    Ok((StatusCode::CREATED, Json(closed)))
}
// ANCHOR_END: report_handlers

// ANCHOR: tax_handlers
/// `?quarter=2026-Q4`
#[derive(Debug, Deserialize)]
pub struct QuarterQuery {
    quarter: String,
}

impl QuarterQuery {
    fn parse(&self) -> Result<taxes::Quarter, ApiError> {
        taxes::Quarter::parse(&self.quarter).ok_or_else(|| {
            ApiError::Invalid(vec![catalogue::FieldError {
                field: "quarter",
                message: format!("{:?} is not a quarter like 2026-Q4", self.quarter),
            }])
        })
    }
}

async fn vat_return(
    caller: Caller,
    State(state): State<AppState>,
    Query(q): Query<QuarterQuery>,
) -> Answer<Json<taxes::VatReturn>> {
    caller.require(Role::Manager)?;
    Ok(Json(taxes::vat_return(&state.pool, q.parse()?).await?))
}

async fn percentage_tax(
    caller: Caller,
    State(state): State<AppState>,
    Query(q): Query<QuarterQuery>,
) -> Answer<Json<taxes::PercentageTax>> {
    caller.require(Role::Manager)?;
    Ok(Json(taxes::percentage_tax(&state.pool, q.parse()?).await?))
}

async fn summary_list_of_sales(
    caller: Caller,
    State(state): State<AppState>,
    Query(q): Query<QuarterQuery>,
) -> Answer<Json<Vec<taxes::SalesListRow>>> {
    caller.require(Role::Manager)?;
    Ok(Json(
        taxes::summary_list_of_sales(&state.pool, q.parse()?).await?,
    ))
}

async fn list_certificates(
    caller: Caller,
    State(state): State<AppState>,
    Query(q): Query<QuarterQuery>,
) -> Answer<Json<Vec<taxes::CertificateRow>>> {
    caller.require(Role::Manager)?;
    Ok(Json(taxes::certificates(&state.pool, q.parse()?).await?))
}

async fn record_certificate(
    caller: Caller,
    State(state): State<AppState>,
    AppJson(certificate): AppJson<taxes::Certificate>,
) -> Answer<(StatusCode, Json<ledger::Entry>)> {
    caller.require(Role::Manager)?;
    let entry = taxes::record_certificate(&state.pool, certificate, &caller.name()).await?;
    Ok((StatusCode::CREATED, Json(entry)))
}
// ANCHOR_END: tax_handlers

// ANCHOR: book_handlers
/// `/v1/books/general-journal.csv?from=…&to=…`, and the same for `general-ledger.csv` and `sales-book.csv`.
async fn book_csv(
    caller: Caller,
    State(state): State<AppState>,
    Path(book): Path<String>,
    Query(period): Query<Period>,
) -> Answer<([(axum::http::HeaderName, String); 2], String)> {
    use axum::http::header::{CONTENT_DISPOSITION, CONTENT_TYPE};
    caller.require(Role::Manager)?;
    let from = required(Period::date(&period.from, "from")?, "from")?;
    let to = required(Period::date(&period.to, "to")?, "to")?;
    let text = match book.as_str() {
        "general-journal.csv" => books::general_journal(&state.pool, from, to).await?,
        "general-ledger.csv" => books::general_ledger(&state.pool, from, to).await?,
        "sales-book.csv" => books::sales_book(&state.pool, from, to).await?,
        _ => return Err(ApiError::NotFound(format!("there is no book {book}"))),
    };
    let file = format!(
        "attachment; filename=\"{}-{from}-{to}.csv\"",
        book.trim_end_matches(".csv")
    );
    Ok((
        [
            (CONTENT_TYPE, "text/csv; charset=utf-8".into()),
            (CONTENT_DISPOSITION, file),
        ],
        text,
    ))
}

#[derive(Debug, Deserialize)]
pub struct Limit {
    #[serde(default = "twenty")]
    limit: i64,
}

fn twenty() -> i64 {
    20
}

/// The audit trail and its check are the owner's: they show what everyone else did.
async fn audit_trail(
    caller: Caller,
    State(state): State<AppState>,
    Query(q): Query<Limit>,
) -> Answer<Json<Vec<audit::Change>>> {
    caller.require(Role::Owner)?;
    Ok(Json(
        audit::trail(&state.pool, q.limit.clamp(1, 500)).await?,
    ))
}

async fn verify_audit(
    caller: Caller,
    State(state): State<AppState>,
) -> Answer<Json<audit::Verification>> {
    caller.require(Role::Owner)?;
    Ok(Json(audit::verify(&state.pool).await?))
}
// ANCHOR_END: book_handlers

// ANCHOR: sign_in
#[derive(Deserialize)]
pub struct Credentials {
    username: String,
    password: String,
}

/// Signs in and sets the session cookie (`auth::session_cookie`).
async fn sign_in(
    State(state): State<AppState>,
    jar: CookieJar,
    AppJson(c): AppJson<Credentials>,
) -> Answer<(CookieJar, StatusCode)> {
    let token = auth::sign_in(&state.pool, &c.username, &c.password).await?;
    Ok((jar.add(auth::session_cookie(token)), StatusCode::NO_CONTENT))
}

async fn sign_out(
    State(state): State<AppState>,
    jar: CookieJar,
) -> Answer<(CookieJar, StatusCode)> {
    if let Some(cookie) = jar.get(SESSION_COOKIE) {
        auth::sign_out(&state.pool, cookie.value()).await?;
    }
    Ok((
        jar.remove(Cookie::from(SESSION_COOKIE)),
        StatusCode::NO_CONTENT,
    ))
}

/// Who the server thinks you are.
async fn me(caller: Caller) -> Json<serde_json::Value> {
    Json(match caller {
        Caller::Staff { username, role } => {
            serde_json::json!({ "staff": username, "role": format!("{role:?}").to_lowercase() })
        }
        Caller::Till { name } => serde_json::json!({ "till": name }),
    })
}
// ANCHOR_END: sign_in

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    /// Sends one request to the router, with an optional JSON body and `Authorization` or `Cookie` header.
    async fn send(
        pool: &PgPool,
        method: &str,
        uri: &str,
        json: Option<&str>,
        auth: Option<(&str, String)>,
    ) -> (StatusCode, String) {
        let mut request = Request::builder().method(method).uri(uri);
        if json.is_some() {
            request = request.header("content-type", "application/json");
        }
        if let Some((name, value)) = auth {
            request = request.header(name, value);
        }
        let request = request
            .body(Body::from(json.unwrap_or("").to_string()))
            .unwrap();
        let response = app(AppState {
            pool: pool.clone(),
            metrics: None,
            site: "target/site".into(),
        })
        .oneshot(request)
        .await
        .unwrap();
        let status = response.status();
        let body = response.into_body().collect().await.unwrap().to_bytes();
        (status, String::from_utf8(body.to_vec()).unwrap())
    }

    fn problem(body: &str) -> serde_json::Value {
        serde_json::from_str(body).unwrap()
    }

    /// A signed-in staff member with `role`, as the cookie header a browser would send.
    async fn signed_in(
        pool: &PgPool,
        username: &str,
        role: Role,
    ) -> Option<(&'static str, String)> {
        auth::add_staff(pool, username, "correct horse battery", role)
            .await
            .unwrap();
        let token = auth::sign_in(pool, username, "correct horse battery")
            .await
            .unwrap();
        Some(("cookie", format!("{SESSION_COOKIE}={token}")))
    }

    // ANCHOR: problem_test
    /// Requests refused before the database is reached, so a pool that never connects will do.
    #[tokio::test]
    async fn refusals_before_the_database_have_the_same_shape() {
        let pool = PgPool::connect_lazy("postgres://nobody@localhost/never-used").unwrap();
        let (status, body) = send(&pool, "GET", "/products", None, None).await; // no /v1
        assert_eq!(
            (status, problem(&body)["type"].as_str()),
            (StatusCode::NOT_FOUND, Some("/problems/not-found"))
        );
        let (status, body) = send(&pool, "GET", "/v1/products", None, None).await; // no credentials
        assert_eq!(
            (status, problem(&body)["type"].as_str()),
            (StatusCode::UNAUTHORIZED, Some("/problems/unauthorized"))
        );
    }
    // ANCHOR_END: problem_test

    // ANCHOR: request_id_test
    #[tokio::test]
    async fn every_answer_carries_the_request_id() {
        let pool = PgPool::connect_lazy("postgres://nobody@localhost/never-used").unwrap();
        let state = AppState {
            pool,
            metrics: None,
            site: "target/site".into(),
        };
        let from_a_till = Request::get("/v1/me")
            .header("x-request-id", "till-1-sale-1025")
            .body(Body::empty())
            .unwrap();
        let response = app(state.clone()).oneshot(from_a_till).await.unwrap();
        assert_eq!(response.headers()["x-request-id"], "till-1-sale-1025"); // kept, so logs on both sides match
        let anonymous = app(state)
            .oneshot(Request::get("/v1/me").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(anonymous.headers()["x-request-id"].len(), 36); // a new UUID
    }
    // ANCHOR_END: request_id_test

    // ANCHOR: test
    /// Each `#[sqlx::test]` gets a fresh, empty database with the migrations applied, and drops it afterwards.
    /// They need a Postgres server: DATABASE_URL, for a role that may create databases. Run them with
    /// `SQLX_OFFLINE=true DATABASE_URL=… cargo test -p back-office -- --include-ignored`.
    #[sqlx::test]
    #[ignore = "needs Postgres: set DATABASE_URL and pass --include-ignored"]
    async fn products_round_trip_through_the_database(pool: PgPool) {
        let ana = signed_in(&pool, "ana", Role::Manager).await;
        let sagada =
            r#"{"barcode":"4801000000078","name":"Sagada beans 1 kg","price":"1150","vat":"V"}"#;
        assert_eq!(
            send(&pool, "POST", "/v1/products", Some(sagada), ana.clone())
                .await
                .0,
            StatusCode::CREATED
        );
        assert_eq!(
            send(&pool, "POST", "/v1/products", Some(sagada), ana.clone())
                .await
                .0,
            StatusCode::CONFLICT
        );
        let (status, body) = send(
            &pool,
            "GET",
            "/v1/products/4801000000078",
            None,
            ana.clone(),
        )
        .await;
        assert_eq!(
            (status, body.contains(r#""price":"1150.00""#)),
            (StatusCode::OK, true)
        );

        let price = Some(r#"{"price":"1199.50"}"#);
        assert_eq!(
            send(
                &pool,
                "PUT",
                "/v1/products/4801000000078/price",
                price,
                ana.clone()
            )
            .await
            .0,
            StatusCode::OK
        );
        let history = sqlx::query!("SELECT old_centavos, new_centavos FROM price_changes")
            .fetch_all(&pool)
            .await
            .unwrap();
        assert_eq!(
            (history[0].old_centavos, history[0].new_centavos),
            (115_000, 119_950)
        );
        let missing = send(
            &pool,
            "PUT",
            "/v1/products/4809999999999/price",
            price,
            ana.clone(),
        )
        .await;
        assert_eq!(missing.0, StatusCode::NOT_FOUND);

        let bad = r#"{"barcode":"48010","name":" ","price":"12.345","vat":"X"}"#;
        let (status, body) = send(&pool, "POST", "/v1/products", Some(bad), ana).await;
        assert_eq!(
            (status, problem(&body)["errors"].as_array().map(Vec::len)),
            (StatusCode::UNPROCESSABLE_ENTITY, Some(4))
        );
    }

    #[sqlx::test]
    #[ignore = "needs Postgres: set DATABASE_URL and pass --include-ignored"]
    async fn a_search_for_a_wildcard_finds_only_that_character(pool: PgPool) {
        let ana = signed_in(&pool, "ana", Role::Manager).await;
        for (barcode, name) in [
            ("4801000000085", "Polvoron 50% off"),
            ("4801000000092", "Polvoron 500 g"),
        ] {
            let json =
                format!(r#"{{"barcode":"{barcode}","name":"{name}","price":"12","vat":"V"}}"#);
            assert_eq!(
                send(&pool, "POST", "/v1/products", Some(&json), ana.clone())
                    .await
                    .0,
                StatusCode::CREATED
            );
        }
        let (_, body) = send(&pool, "GET", "/v1/products?q=50%25", None, ana).await; // %25 is "%" in a URL
        assert!(
            body.contains("50% off") && !body.contains("500 g"),
            "{body}"
        );
    }
    // ANCHOR_END: test

    // ANCHOR: auth_test
    /// The fixtures (src/fixtures/*.sql) load staff and products into the fresh database before the test.
    #[sqlx::test(fixtures("staff", "products"))]
    #[ignore = "needs Postgres: set DATABASE_URL and pass --include-ignored"]
    async fn who_may_do_what(pool: PgPool) {
        let price = Some(r#"{"price":"155"}"#);
        let cappuccino = "/v1/products/4801000000016";
        let session = |token: String| Some(("cookie", format!("{SESSION_COOKIE}={token}")));

        let ben = session(
            auth::sign_in(&pool, "ben", "correct horse battery")
                .await
                .unwrap(),
        );
        assert_eq!(
            send(&pool, "GET", cappuccino, None, ben.clone()).await.0,
            StatusCode::OK
        );
        let (status, body) = send(&pool, "PUT", &format!("{cappuccino}/price"), price, ben).await;
        let detail = problem(&body)["detail"].clone();
        assert_eq!(
            (status, detail.as_str()),
            (StatusCode::FORBIDDEN, Some("this needs a manager or above"))
        );

        let till = auth::new_till_token(&pool, "Counter 1").await.unwrap();
        let bearer = Some(("authorization", format!("Bearer {till}")));
        assert_eq!(
            send(&pool, "GET", cappuccino, None, bearer.clone()).await.0,
            StatusCode::OK
        );
        assert_eq!(
            send(&pool, "PUT", &format!("{cappuccino}/price"), price, bearer)
                .await
                .0,
            StatusCode::FORBIDDEN
        );

        let forged = Some(("authorization", "Bearer 00000000".to_string()));
        assert_eq!(
            send(&pool, "GET", cappuccino, None, forged).await.0,
            StatusCode::UNAUTHORIZED
        );
        assert!(auth::sign_in(&pool, "ben", "wrong password").await.is_err());
        assert!(
            auth::sign_in(&pool, "nobody", "correct horse battery")
                .await
                .is_err()
        );
    }
    // ANCHOR_END: auth_test
}
