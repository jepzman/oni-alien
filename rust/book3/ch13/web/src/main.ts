// Book 3, chapter 13: the page stays TypeScript; only the shop's rules come from Rust, as one Wasm module.
// ANCHOR: main
import init, { priceBreakdown, priceProblem } from "../pkg/book3_ch13.js";
import wasmUrl from "../pkg/book3_ch13_bg.wasm?url"; // Vite copies the module and gives its final address

await init({ module_or_path: wasmUrl }); // fetch and compile the module, once

const price = document.querySelector<HTMLInputElement>("#price")!;
const vat = document.querySelector<HTMLSelectElement>("#vat")!;
const result = document.querySelector<HTMLOutputElement>("#result")!;

function update(): void {
  const problem = priceProblem(price.value); // string | undefined, as the .d.ts says
  if (price.value === "" || problem !== undefined) {
    result.textContent = price.value === "" ? "Type a price." : `The price ${problem}`;
    return;
  }
  const b = priceBreakdown(price.value, vat.value);
  result.textContent = `₱${b.gross} = ₱${b.net} + VAT ₱${b.vat}`;
  b.free(); // the Breakdown lives in Wasm memory (chapter 9)
}
price.addEventListener("input", update);
vat.addEventListener("change", update);
// ANCHOR_END: main
