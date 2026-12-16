// Book 3, chapter 13: does not type-check (on purpose). The Rust function takes two strings.
// ANCHOR: wrong
import { priceBreakdown } from "../pkg/book3_ch13.js";

const b = priceBreakdown(395, "V"); // a number where Rust's &str expects a string
console.log(b.vatCentavos); // and a property this module's Breakdown doesn't have
// ANCHOR_END: wrong
