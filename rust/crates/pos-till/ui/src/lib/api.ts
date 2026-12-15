// The till's Rust commands, with TypeScript types that match the Rust structs (serde's camelCase).
// ANCHOR: api
import { invoke } from "@tauri-apps/api/core";

export interface ProductView {
  id: number;
  name: string;
  price: string;
  vatMarker: string;
}

export interface CartLineView {
  name: string;
  quantity: number;
  amount: string;
}

export interface CartView {
  lines: CartLineView[];
  vatableSales: string;
  vatAmount: string;
  vatExemptSales: string;
  total: string;
}

export const catalogue = () => invoke<ProductView[]>("catalogue");
export const addToCart = (id: number) => invoke<CartView>("add_to_cart", { id });
export const clearCart = () => invoke<CartView>("clear_cart");
// ANCHOR_END: api
