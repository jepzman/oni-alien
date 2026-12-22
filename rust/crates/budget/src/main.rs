//! Book 4, chapter 11: a performance budget across targets. Reads rust/budget.toml and checks what each target costs
//! (sizes of what ships, and the time of the core's hot paths) against it.
//!
//!   cargo run --release -p budget -- check budget.toml [--only PREFIX]... [--require]
//!
//! A size whose file isn't built on this machine is reported as "not built", and fails only with --require, so one
//! budget file serves every CI job: each builds its targets and checks those.
use pos_core::sample::at;
use pos_core::{Line, Money, TaxTreatment};
use pos_till_logic::{BuyerInput, Till};
use serde::Deserialize;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

// ANCHOR: budget
#[derive(Deserialize)]
struct Budget {
    #[serde(default)]
    size: Vec<Size>,
    #[serde(default)]
    time: Vec<Time>,
}

/// The size of a file that ships, as built or as downloaded (`gzip = true`: what a browser transfers).
#[derive(Deserialize)]
struct Size {
    name: String,
    /// Relative to the budget file; `*` may stand for part of the file name.
    path: String,
    limit_kb: u64,
    #[serde(default)]
    gzip: bool,
}

/// The median time of one of the core's hot paths, measured in this process (build with --release).
#[derive(Deserialize)]
struct Time {
    name: String,
    bench: String,
    limit_us: u64,
}
// ANCHOR_END: budget

enum Verdict {
    Within(u64, u64),
    Over(u64, u64),
    NotBuilt,
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (Some("check"), Some(file)) = (args.first().map(String::as_str), args.get(1)) else {
        // A command-line tool's usage goes to stderr, which the workspace's lint otherwise reserves for logging.
        #[expect(
            clippy::print_stderr,
            reason = "the usage message of a command-line tool"
        )]
        {
            eprintln!("usage: budget check BUDGET.toml [--only PREFIX]... [--require]");
        }
        return ExitCode::from(2);
    };
    let only: Vec<&str> = args
        .windows(2)
        .filter(|w| w[0] == "--only")
        .map(|w| w[1].as_str())
        .collect();
    let require = args.iter().any(|a| a == "--require");
    let text = std::fs::read_to_string(file).expect("the budget file");
    let budget: Budget = toml::from_str(&text).expect("a valid budget file");
    let base = Path::new(file).parent().unwrap_or(Path::new("."));
    let wanted = |name: &str| only.is_empty() || only.iter().any(|p| name.starts_with(p));

    let mut failed = false;
    let mut out = std::io::stdout().lock();
    writeln!(
        out,
        "{:<34} {:>12} {:>12} {:>9}",
        "target", "measured", "budget", "headroom"
    )
    .unwrap();
    for size in budget.size.iter().filter(|s| wanted(&s.name)) {
        let verdict = match find(base, &size.path) {
            Some(path) => judge(measure(&path, size.gzip), size.limit_kb * 1024),
            None => Verdict::NotBuilt,
        };
        failed |= report(&mut out, &size.name, &verdict, kb, require);
    }
    for time in budget.time.iter().filter(|t| wanted(&t.name)) {
        let verdict = judge(bench(&time.bench), time.limit_us * 1000);
        failed |= report(&mut out, &time.name, &verdict, us, require);
    }
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn judge(measured: u64, limit: u64) -> Verdict {
    if measured <= limit {
        Verdict::Within(measured, limit)
    } else {
        Verdict::Over(measured, limit)
    }
}

/// Prints one line; true if it fails the check.
fn report(
    out: &mut impl Write,
    name: &str,
    verdict: &Verdict,
    unit: fn(u64) -> String,
    require: bool,
) -> bool {
    match *verdict {
        Verdict::Within(m, l) | Verdict::Over(m, l) => {
            let headroom = (l as f64 - m as f64) / l as f64 * 100.0;
            let over = matches!(verdict, Verdict::Over(..));
            let mark = if over { "  OVER" } else { "" };
            writeln!(
                out,
                "{name:<34} {:>12} {:>12} {headroom:>8.0}%{mark}",
                unit(m),
                unit(l)
            )
            .unwrap();
            over
        }
        Verdict::NotBuilt => {
            writeln!(out, "{name:<34} {:>12}", "not built").unwrap();
            require
        }
    }
}

fn kb(bytes: u64) -> String {
    if bytes >= 10 * 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / 1_048_576.0)
    } else {
        format!("{} KB", bytes.div_ceil(1024))
    }
}

fn us(nanos: u64) -> String {
    format!("{:.1} µs", nanos as f64 / 1000.0)
}

// ANCHOR: measure
/// The first file matching `pattern` (a `*` in the file name only), relative to `base`.
fn find(base: &Path, pattern: &str) -> Option<PathBuf> {
    let full = base.join(pattern);
    let name = full.file_name()?.to_str()?.to_owned();
    let Some((before, after)) = name.split_once('*') else {
        return full.is_file().then_some(full);
    };
    let mut found: Vec<PathBuf> = std::fs::read_dir(full.parent()?)
        .ok()?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with(before) && n.ends_with(after))
        })
        .collect();
    found.sort();
    found.into_iter().next()
}

/// The file's size, or its size gzip-compressed at level 9 (what a web server sends with compression on).
fn measure(path: &Path, gzip: bool) -> u64 {
    let bytes = std::fs::read(path).expect("a readable file");
    if !gzip {
        return bytes.len() as u64;
    }
    let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best());
    encoder.write_all(&bytes).unwrap();
    encoder.finish().unwrap().len() as u64
}
// ANCHOR_END: measure

// ANCHOR: bench
/// The median of 201 runs, after 20 to warm up, in nanoseconds. A median, because a CI machine is shared: a few
/// runs are slowed by other work, and the median ignores them where a mean wouldn't.
fn bench(name: &str) -> u64 {
    let run: Box<dyn Fn()> = match name {
        "checkout" => Box::new(|| drop(std::hint::black_box(busy_checkout()))),
        "sale-message" => {
            let (till, invoice) = busy_checkout();
            Box::new(move || {
                let sale = till.sale_message(&invoice, "cash").unwrap();
                std::hint::black_box(serde_json::to_string(&sale).unwrap());
            })
        }
        other => panic!("no bench called {other:?}"),
    };
    for _ in 0..20 {
        run();
    }
    let mut times: Vec<u64> = (0..201)
        .map(|_| {
            let start = Instant::now();
            run();
            start.elapsed().as_nanos() as u64
        })
        .collect();
    times.sort_unstable();
    times[times.len() / 2]
}

/// A busy sale: forty scans across a catalogue of six, each VAT treatment, checked out.
fn busy_checkout() -> (Till, pos_core::Invoice) {
    let treatments = [
        TaxTreatment::Vatable,
        TaxTreatment::Exempt,
        TaxTreatment::ZeroRated,
    ];
    let catalogue = (0..6)
        .map(|i| {
            let line = Line {
                description: format!("Product {i}"),
                quantity: 1,
                unit_price: Money::centavos(4_500 + 1_000 * i),
                treatment: treatments[i as usize % 3],
                discountable: true,
            };
            (format!("480100000{i:04}"), line)
        })
        .collect();
    let mut till = Till::new();
    till.set_catalogue(catalogue);
    for scan in 0..40 {
        till.add(scan % 6).unwrap();
    }
    let (invoice, _) = till
        .checkout(at(9, 42), &BuyerInput::default(), 32)
        .unwrap();
    (till, invoice)
}
// ANCHOR_END: bench
