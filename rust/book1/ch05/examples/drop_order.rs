//! Chapter 5 · when values are dropped. A type that announces it.
// ANCHOR: drop
struct Tab {
    table: u32,
}

impl Drop for Tab {
    fn drop(&mut self) {
        println!("  tab for table {} dropped", self.table);
    }
}

fn main() {
    let _four = Tab { table: 4 };
    {
        let _seven = Tab { table: 7 };
        println!("inner scope ends");
    } // table 7 is dropped here
    let nine = Tab { table: 9 };
    let moved = nine; // moving does not drop: the tab now lives in `moved`
    println!("moved table {}", moved.table);
    println!("main ends");
} // dropped in reverse order of declaration: `moved` (9) first, then table 4
// ANCHOR_END: drop
