// Book 3, chapter 8: loads book3_ch08.wasm with nothing but the WebAssembly API every browser (and Node) has,
// and calls its exports by hand. Usage: node run.mjs path/to/book3_ch08.wasm
import { readFile } from "node:fs/promises";

// ANCHOR: load
const bytes = await readFile(process.argv[2]);
let memory; // the module's memory, known once it is instantiated
const imports = {
  shop: {
    // The one function the module may call: it gets a place in memory and a length, and reads the text there.
    log(ptr, len) {
      const text = new TextDecoder().decode(new Uint8Array(memory.buffer, ptr, len));
      console.log(`  [from wasm] ${text}`);
    },
  },
};
const { instance } = await WebAssembly.instantiate(bytes, imports);
const wasm = instance.exports;
memory = wasm.memory;
// ANCHOR_END: load

// ANCHOR: numbers
console.log("vat_in(11200n) =", wasm.vat_in(11200n)); // i64 is a BigInt in JavaScript
try {
  wasm.vat_in(11200);
} catch (e) {
  console.log("vat_in(11200) threw", `${e.name}: ${e.message}`);
}
// ANCHOR_END: numbers

// ANCHOR: strings
function parseMoney(text) {
  const utf8 = new TextEncoder().encode(text);
  const ptr = wasm.alloc(utf8.length); // room in the module's memory
  new Uint8Array(memory.buffer, ptr, utf8.length).set(utf8); // copy the bytes in
  const centavos = wasm.parse_money(ptr, utf8.length);
  wasm.dealloc(ptr, utf8.length); // and give the room back
  return centavos === -(2n ** 63n) ? null : centavos;
}
for (const text of ["1,234.50", "75", "twelve"]) {
  console.log(`parseMoney(${JSON.stringify(text)}) =`, parseMoney(text));
}
// ANCHOR_END: strings

console.log("check_receipt(11200n, 1200n) =", wasm.check_receipt(11200n, 1200n));
console.log("check_receipt(11200n, 1344n) =", wasm.check_receipt(11200n, 1344n));

// ANCHOR: sandbox
console.log("can_read_files() =", wasm.can_read_files());
try {
  wasm.seconds_since_1970();
} catch (e) {
  console.log("seconds_since_1970() threw", `${e.name}: ${e.message}`);
}
// ANCHOR_END: sandbox

console.log("memory:", memory.buffer.byteLength / 65536, "pages of 64 KiB");
