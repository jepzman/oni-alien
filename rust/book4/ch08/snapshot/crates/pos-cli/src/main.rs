//! `pos`: the workshop POS on the command line.
//!
//!     pos invoice [--width 32|42|48] [--senior] [--business] [--non-vat] [--journal]
//!
//! Prints a sample invoice from the café-and-shop example data. Every business, TIN and registration number here
//! is made up, and the software is not BIR-accredited: this is a teaching system.

use std::process::ExitCode;

use pos_core::render::{MIN_WIDTH, render};
use pos_core::{Account, Side, sale_entry};
use pos_core::{
    Buyer, BuyerDetails, Date, DateTime, Discount, DiscountKind, InvoiceDraft, InvoiceSeries, Line,
    Money, PosRegistration, Seller, SoftwareProvider, TaxRules, TaxTreatment, Tin, VatStatus,
};

const USAGE: &str =
    "usage: pos invoice [--width N] [--senior] [--business] [--non-vat] [--journal]";

#[expect(
    clippy::print_stderr,
    reason = "the one place the tool reports an error to its user"
)]
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(text) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("pos: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> Result<String, String> {
    let (command, flags) = args.split_first().ok_or(USAGE)?;
    if command != "invoice" {
        return Err(USAGE.into());
    }
    let mut width = 42;
    let (mut senior, mut business, mut non_vat, mut journal) = (false, false, false, false);
    let mut i = 0;
    while i < flags.len() {
        match flags[i].as_str() {
            "--width" => {
                i += 1;
                width = flags
                    .get(i)
                    .and_then(|w| w.parse().ok())
                    .ok_or("--width needs a number")?;
                if width < MIN_WIDTH {
                    return Err(format!("--width must be at least {MIN_WIDTH}"));
                }
            }
            "--senior" => senior = true,
            "--business" => business = true,
            "--non-vat" => non_vat = true,
            "--journal" => journal = true,
            other => return Err(format!("unknown option {other}\n{USAGE}")),
        }
        i += 1;
    }

    let e = |err: pos_core::InvoiceError| err.to_string();
    let rules = TaxRules::philippines_2026();
    let seller = Seller {
        registered_name: "Bahay Kalakal Trading Corp.".into(),
        business_name: Some("Kape't Tinapay Cafe & Pantry".into()),
        address: "12 Mabini St., Brgy. San Roque, Marikina City 1801".into(),
        tin: Tin::parse("123-456-789-00000").map_err(e)?,
        vat_status: if non_vat {
            VatStatus::NonVat
        } else {
            VatStatus::VatRegistered
        },
    };
    let pos = PosRegistration {
        min: "SAMPLE000001".into(),
        serial_no: "WS-TILL-01".into(),
        certificate_no: "SAMPLE-AC-0001".into(),
        certificate_date: Date::new(2026, 1, 5).map_err(e)?,
    };
    let provider = SoftwareProvider {
        name: "The Rust Workshop (sample, not accredited)".into(),
        address: "github.com/jepzman/oni-alien".into(),
        tin: Tin::parse("000-000-000-00000").map_err(e)?,
        accreditation_no: "NOT ACCREDITED".into(),
        accreditation_date: Date::new(2026, 12, 15).map_err(e)?,
    };

    let item = |description: &str, quantity: u32, centavos: i64, treatment, discountable| Line {
        description: description.into(),
        quantity,
        unit_price: Money::centavos(centavos),
        treatment,
        discountable,
    };
    let mut lines = vec![
        item("Cappuccino 12 oz", 2, 15_000, TaxTreatment::Vatable, true),
        item("Ensaymada, ube", 1, 8_500, TaxTreatment::Vatable, true),
        item(
            "Lakatan bananas (per kg)",
            1,
            12_000,
            TaxTreatment::Exempt,
            true,
        ),
        item(
            "Ground coffee 250 g, Benguet",
            1,
            39_500,
            TaxTreatment::Vatable,
            false,
        ),
    ];
    if business {
        lines.push(item(
            "Coffee beans 1 kg, Sagada (wholesale)",
            1,
            115_000,
            TaxTreatment::Vatable,
            false,
        ));
    }

    let draft = InvoiceDraft {
        at: DateTime::new(Date::new(2026, 12, 15).map_err(e)?, 9, 42).map_err(e)?,
        lines,
        buyer: if business {
            Buyer::Business(Some(BuyerDetails {
                name: "Cafe Uno Inc.".into(),
                address: "5 Jupiter St., Bel-Air, Makati City 1209".into(),
                tin: Tin::parse("111-222-333-00000").map_err(e)?,
            }))
        } else {
            Buyer::Consumer
        },
        discount: senior.then(|| Discount {
            kind: DiscountKind::SeniorCitizen,
            holder_name: "Lourdes M. Reyes".into(),
            id_no: "MKN-2019-004512".into(),
            holder_tin: None,
        }),
    };

    let mut series = InvoiceSeries::starting_at(1_024);
    let invoice = draft
        .issue(&mut series, &rules, &seller, &pos, &provider)
        .map_err(e)?;
    let mut text = render(&invoice, width);
    if journal {
        let entry = sale_entry(&invoice, Account::Cash);
        text.push_str(&format!(
            "\nJournal entry, {}: {}\n",
            entry.at(),
            entry.memo()
        ));
        for line in entry.lines() {
            let (debit, credit) = match line.side {
                Side::Debit => (line.amount.to_string(), String::new()),
                Side::Credit => (String::new(), line.amount.to_string()),
            };
            let row = format!("  {:<30} {debit:>10} {credit:>10}", line.account);
            text.push_str(row.trim_end());
            text.push('\n');
        }
    }
    Ok(text)
}
