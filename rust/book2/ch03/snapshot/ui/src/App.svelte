<script lang="ts">
  // ANCHOR: script
  import { onMount } from "svelte";
  import { addToCart, catalogue, clearCart, type CartView, type ProductView } from "./lib/api";

  let products = $state<ProductView[]>([]);
  let cart = $state<CartView | null>(null);
  let problem = $state("");

  onMount(async () => {
    products = await catalogue();
    cart = await clearCart();
  });

  async function add(id: number) {
    try {
      cart = await addToCart(id);
      problem = "";
    } catch (error) {
      problem = String(error); // a Rust Err(String) arrives here
    }
  }
  // ANCHOR_END: script
</script>

<main>
  <section class="products">
    <h1>Kape't Tinapay</h1>
    <div class="grid">
      {#each products as p (p.id)}
        <button onclick={() => add(p.id)}>
          <span class="name">{p.name}</span>
          <span class="price">₱{p.price} <small>{p.vatMarker}</small></span>
        </button>
      {/each}
    </div>
    {#if problem}<p class="problem">{problem}</p>{/if}
  </section>

  <section class="cart">
    <h2>Sale</h2>
    {#if cart && cart.lines.length > 0}
      <ul>
        {#each cart.lines as line}
          <li><span>{line.quantity} × {line.name}</span><span>{line.amount}</span></li>
        {/each}
      </ul>
      <dl>
        <dt>VATable sales</dt><dd>{cart.vatableSales}</dd>
        <dt>VAT 12%</dt><dd>{cart.vatAmount}</dd>
        <dt>VAT-exempt sales</dt><dd>{cart.vatExemptSales}</dd>
      </dl>
      <p class="total"><span>Total</span><span>₱{cart.total}</span></p>
      <button class="clear" onclick={async () => (cart = await clearCart())}>New sale</button>
    {:else}
      <p class="empty">Tap a product to start a sale.</p>
    {/if}
  </section>
</main>

<style>
  :global(body) { margin: 0; font-family: system-ui, sans-serif; background: #fbf8f3; color: #1e1b18; }
  main { display: grid; grid-template-columns: 3fr 2fr; height: 100vh; }
  .products { padding: 20px; }
  h1 { margin: 0 0 16px; font-size: 22px; }
  .grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 10px; }
  .grid button { display: flex; flex-direction: column; gap: 6px; text-align: left; padding: 14px; min-height: 84px;
    border: 1px solid #ddd3c6; border-radius: 8px; background: #fff; font: inherit; cursor: pointer; }
  .grid button:active { background: #f6e3d8; }
  .name { font-weight: 600; }
  .price { color: #a63c0c; }
  .cart { background: #2b2622; color: #ece5dc; padding: 20px; display: flex; flex-direction: column; }
  h2 { margin: 0 0 12px; font-size: 18px; }
  ul { list-style: none; margin: 0; padding: 0; flex: 1; }
  li, .total { display: flex; justify-content: space-between; padding: 6px 0; }
  dl { display: grid; grid-template-columns: 1fr auto; gap: 2px 12px; font-size: 13px; color: #b3a898; margin: 8px 0; }
  dd { margin: 0; text-align: right; }
  .total { font-size: 22px; font-weight: 700; border-top: 1px solid #5c544c; padding-top: 10px; }
  .clear { margin-top: 12px; padding: 12px; font: inherit; border: 0; border-radius: 8px; background: #c2571a; color: #fff; }
  .empty { color: #b3a898; }
  .problem { color: #a63c0c; }
</style>
