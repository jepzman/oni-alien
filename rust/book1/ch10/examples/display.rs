//! Chapter 10 · Display and From on the Pesos type.
use b1_ch10::Pesos;

fn main() {
    // ANCHOR: main
    let due = Pesos(38_500);
    println!("due: {due}");
    println!("[{due:>12}]");
    println!("{due:?}");
    let tip: Pesos = 5_000.into(); // From<i64> gives us Into<Pesos> for free
    println!("tip: {tip}");
    println!("bigger? {}", due > tip);
    // ANCHOR_END: main
}
