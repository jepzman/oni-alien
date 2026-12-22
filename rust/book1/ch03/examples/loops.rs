//! Chapter 3 · loop, while and for.
fn main() {
    // ANCHOR: for
    for table in 1..=3 {
        println!("table {table} is free");
    }
    let prices = [15_000, 8_500, 39_500];
    let mut total = 0;
    for price in prices {
        total += price;
    }
    println!("total {total}");
    // ANCHOR_END: for

    // ANCHOR: while
    let mut float = 200_000; // the cash drawer's opening float, ₱2,000
    let mut refunds = 0;
    while float > 0 {
        float -= 50_000; // a ₱500 refund at a time
        refunds += 1;
    }
    println!("float gone after {refunds} refunds, now {float}");
    // ANCHOR_END: while

    // ANCHOR: loop
    let mut serial = 1_021;
    let used = [1_021, 1_022, 1_023];
    let next = loop {
        if !used.contains(&serial) {
            break serial; // the loop's value
        }
        serial += 1;
    };
    println!("next free invoice number: {next}");
    // ANCHOR_END: loop
}
