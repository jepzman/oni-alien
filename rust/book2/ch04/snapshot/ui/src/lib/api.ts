// The till's Rust commands. The types are generated from the Rust structs by ts-rs (cargo test writes
// src/lib/bindings/), so a field renamed in Rust breaks the TypeScript build instead of the till.
// ANCHOR: api
import { invoke } from "@tauri-apps/api/core";
import type { CartView } from "./bindings/CartView";
import type { CommandError } from "./bindings/CommandError";
import type { ProductView } from "./bindings/ProductView";

export type { CartView, CommandError, ProductView };

export const catalogue = () => invoke<ProductView[]>("catalogue");
export const addToCart = (id: number) => invoke<CartView>("add_to_cart", { id });
export const scan = (code: string) => invoke<CartView>("scan", { code });
export const setQuantity = (index: number, quantity: number) =>
  invoke<CartView>("set_quantity", { index, quantity });
export const removeLine = (index: number) => invoke<CartView>("remove_line", { index });
export const clearCart = () => invoke<CartView>("clear_cart");

/** A rejected command's error, as the Rust side sent it. */
export function asCommandError(error: unknown): CommandError {
  if (typeof error === "object" && error !== null && "kind" in error && "message" in error) {
    return error as CommandError;
  }
  return { kind: "unknownProduct", message: String(error) }; // not from our commands: show it as it is
}
// ANCHOR_END: api
