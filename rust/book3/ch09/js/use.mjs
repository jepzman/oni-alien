// Book 3, chapter 9: the package wasm-bindgen made (with --target web, the same one a page would load), used from
// Node like any JavaScript module. Usage: node use.mjs path/to/package
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";

const pkg = resolve(process.argv[2]);
// ANCHOR: use
const { default: init, parseMoney, PriceBreakdown, logCheck } = await import(`${pkg}/book3_ch09.js`);
await init({ module_or_path: await readFile(`${pkg}/book3_ch09_bg.wasm`) }); // a page passes a URL instead

console.log('parseMoney("1,234.50") =', parseMoney("1,234.50")); // still a BigInt: it's an i64
try {
  parseMoney("12.345");
} catch (e) {
  console.log(`parseMoney("12.345") threw ${e.constructor.name}: ${e.message}`);
}

const price = new PriceBreakdown("1,120.00"); // a Rust struct in Wasm memory; `price` holds its address
console.log(`gross ${price.gross} = net ${price.net} + VAT ${price.vat} (${price.vatCentavos} centavos)`);
price.free(); // give the struct back now, rather than whenever the garbage collector notices

logCheck("75.00");
logCheck("seventy-five");
// ANCHOR_END: use
