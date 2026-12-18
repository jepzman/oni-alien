//! Chapter 12 · the day's reports.
use b1_ch12::{InvoiceNumbers, Line, best_seller, big_lines, reprice, total, vatable_total};

fn main() {
    let lines = vec![
        Line {
            description: "Cappuccino 12 oz".into(),
            quantity: 2,
            unit_centavos: 15_000,
            vatable: true,
        },
        Line {
            description: "Lakatan bananas, kg".into(),
            quantity: 3,
            unit_centavos: 12_000,
            vatable: false,
        },
        Line {
            description: "Ensaymada, ube".into(),
            quantity: 1,
            unit_centavos: 8_500,
            vatable: true,
        },
    ];
    // ANCHOR: main
    println!("total {}, VATable {}", total(&lines), vatable_total(&lines));
    if let Some(line) = best_seller(&lines) {
        println!("best seller: {}", line.description);
    }
    println!("over ₱300: {:?}", big_lines(&lines, 30_000));

    let (vatable, exempt): (Vec<&Line>, Vec<&Line>) = lines.iter().partition(|line| line.vatable);
    println!("{} VATable lines, {} exempt", vatable.len(), exempt.len());

    for (number, line) in InvoiceNumbers::starting_at(1_024).zip(&lines) {
        println!("{number:010}  {}", line.description);
    }

    let mut prices: Vec<i64> = lines.iter().map(|line| line.unit_centavos).collect();
    reprice(&mut prices, |p| p / 100 * 100 + 75); // every price ends in .75
    println!("{prices:?}");
    // ANCHOR_END: main
}
