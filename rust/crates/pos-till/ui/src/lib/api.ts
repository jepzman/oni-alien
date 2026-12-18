// The till's Rust commands. The types are generated from the Rust structs by ts-rs (cargo test writes
// src/lib/bindings/), so a field renamed in Rust breaks the TypeScript build instead of the till.
// ANCHOR: api
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { BuyerInput } from "./bindings/BuyerInput";
import type { CartView } from "./bindings/CartView";
import type { CheckoutView } from "./bindings/CheckoutView";
import type { CommandError } from "./bindings/CommandError";
import type { DaySummary } from "./bindings/DaySummary";
import type { HardwareInfo } from "./bindings/HardwareInfo";
import type { JournalCheck } from "./bindings/JournalCheck";
import type { PrinterEvent } from "./bindings/PrinterEvent";
import type { ProductView } from "./bindings/ProductView";
import type { ReadingView } from "./bindings/ReadingView";
import type { UpdateInfo } from "./bindings/UpdateInfo";

export type { BuyerInput, CartView, CheckoutView, CommandError, DaySummary, HardwareInfo, JournalCheck, PrinterEvent, ProductView, ReadingView, UpdateInfo };

export const catalogue = () => invoke<ProductView[]>("catalogue");
export const addToCart = (id: number) => invoke<CartView>("add_to_cart", { id });
export const scan = (code: string) => invoke<CartView>("scan", { code });
export const setQuantity = (index: number, quantity: number) =>
  invoke<CartView>("set_quantity", { index, quantity });
export const removeLine = (index: number) => invoke<CartView>("remove_line", { index });
export const clearCart = () => invoke<CartView>("clear_cart");
export const checkout = (buyer: BuyerInput) => invoke<CheckoutView>("checkout", { buyer });
export const daySummary = () => invoke<DaySummary>("day_summary");
export const crashNotice = () => invoke<string | null>("crash_notice");
export const checkUpdate = () => invoke<UpdateInfo>("check_update");
export const installUpdate = () => invoke<void>("install_update");
export const verifyJournal = () => invoke<JournalCheck>("verify_journal");
export const xReading = () => invoke<ReadingView>("x_reading");
export const zReading = () => invoke<ReadingView>("z_reading");
export const voidInvoice = (number: string, reason: string) => invoke<void>("void_invoice", { number, reason });
export const hardwareInfo = () => invoke<HardwareInfo>("hardware_info");

/** Calls `handler` for every "printer" event from Rust; returns the function that stops listening. */
export const onPrinter = (handler: (event: PrinterEvent) => void): Promise<UnlistenFn> =>
  listen<PrinterEvent>("printer", (event) => handler(event.payload));

/** Calls `handler` when the back office's catalogue changes reach the till (Book 4, chapter 5). */
export const onCatalogueChanged = (handler: () => void): Promise<UnlistenFn> =>
  listen("catalogue-changed", () => handler());

/** A rejected command's error, as the Rust side sent it. */
export function asCommandError(error: unknown): CommandError {
  if (typeof error === "object" && error !== null && "kind" in error && "message" in error) {
    return error as CommandError;
  }
  return { kind: "unknownProduct", message: String(error) }; // not from our commands: show it as it is
}
// ANCHOR_END: api
