<script lang="ts">
  import { onMount, tick } from "svelte";
  import {
    addToCart, asCommandError, catalogue, clearCart, removeLine, scan, setQuantity,
    type CartView, type CommandError, type ProductView,
  } from "./lib/api";

  let products = $state<ProductView[]>([]);
  let cart = $state<CartView | null>(null);
  let problem = $state<CommandError | null>(null);
  let typed = $state("");
  let scanBox: HTMLInputElement;

  onMount(async () => {
    products = await catalogue();
    cart = await clearCart();
    scanBox.focus();
  });

  // ANCHOR: run
  /** Runs one command; shows its error instead of the new cart if it fails, and gives focus back to the scan box. */
  async function run(command: () => Promise<CartView>) {
    try {
      cart = await command();
      problem = null;
    } catch (error) {
      problem = asCommandError(error);
    }
    await tick();
    scanBox.focus();
  }

  async function submitScan(event: SubmitEvent) {
    event.preventDefault();
    const code = typed;
    typed = "";
    await run(() => scan(code));
  }
  // ANCHOR_END: run
</script>

<main>
  <section class="products">
    <h1>Kape't Tinapay</h1>
    <form class="scan" onsubmit={submitScan}>
      <label for="scan">Scan or type a barcode</label>
      <input id="scan" bind:this={scanBox} bind:value={typed} autocomplete="off" inputmode="numeric" />
    </form>
    {#if problem}
      <p class="problem {problem.kind}" role="alert">{problem.message}</p>
    {/if}
    <div class="grid">
      {#each products as p (p.id)}
        <button onclick={() => run(() => addToCart(p.id))}>
          <span class="name">{p.name}</span>
          <span class="price">₱{p.price} <small>{p.vatMarker}</small></span>
        </button>
      {/each}
    </div>
  </section>

  <section class="cart">
    <h2>Sale</h2>
    {#if cart && cart.lines.length > 0}
      <ul>
        {#each cart.lines as line, i}
          <li>
            <span class="qty">
              <button aria-label="One less" onclick={() => run(() => line.quantity > 1 ? setQuantity(i, line.quantity - 1) : removeLine(i))}>−</button>
              {line.quantity}
              <button aria-label="One more" onclick={() => run(() => setQuantity(i, line.quantity + 1))}>+</button>
            </span>
            <span class="item">{line.name}</span>
            <span>{line.amount}</span>
          </li>
        {/each}
      </ul>
      <dl>
        <dt>VATable sales</dt><dd>{cart.vatableSales}</dd>
        <dt>VAT 12%</dt><dd>{cart.vatAmount}</dd>
        <dt>VAT-exempt sales</dt><dd>{cart.vatExemptSales}</dd>
      </dl>
      <p class="total"><span>Total</span><span>₱{cart.total}</span></p>
      <button class="clear" onclick={() => run(clearCart)}>New sale</button>
    {:else}
      <p class="empty">Scan or tap a product to start a sale.</p>
    {/if}
  </section>
</main>

<style>
  :global(body) { margin: 0; font-family: system-ui, sans-serif; background: #fbf8f3; color: #1e1b18; }
  main { display: grid; grid-template-columns: 3fr 2fr; height: 100vh; }
  .products { padding: 20px; overflow: auto; }
  h1 { margin: 0 0 12px; font-size: 22px; }
  .scan { display: flex; gap: 10px; align-items: center; margin-bottom: 12px; }
  .scan label { font-size: 13px; color: #5c544c; }
  .scan input { flex: 1; font: 18px ui-monospace, monospace; padding: 8px 10px; border: 1px solid #ddd3c6; border-radius: 6px; }
  .grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 10px; }
  .grid button { display: flex; flex-direction: column; gap: 6px; text-align: left; padding: 14px; min-height: 84px;
    border: 1px solid #ddd3c6; border-radius: 8px; background: #fff; font: inherit; cursor: pointer; }
  .grid button:active { background: #f6e3d8; }
  .name { font-weight: 600; }
  .price { color: #a63c0c; }
  .problem { margin: 0 0 12px; padding: 10px 12px; border-radius: 6px; background: #fbeadc; color: #8a3208; }
  .problem.misreadBarcode { background: #fff4c2; color: #5a4a00; }
  .cart { background: #2b2622; color: #ece5dc; padding: 20px; display: flex; flex-direction: column; }
  h2 { margin: 0 0 12px; font-size: 18px; }
  ul { list-style: none; margin: 0; padding: 0; flex: 1; overflow: auto; }
  li { display: grid; grid-template-columns: auto 1fr auto; gap: 10px; align-items: center; padding: 6px 0; }
  .qty { display: inline-flex; align-items: center; gap: 6px; }
  .qty button { width: 28px; height: 28px; border: 1px solid #5c544c; border-radius: 6px; background: none; color: inherit; font: inherit; }
  .total { display: flex; justify-content: space-between; font-size: 22px; font-weight: 700; border-top: 1px solid #5c544c; padding-top: 10px; }
  dl { display: grid; grid-template-columns: 1fr auto; gap: 2px 12px; font-size: 13px; color: #b3a898; margin: 8px 0; }
  dd { margin: 0; text-align: right; }
  .clear { margin-top: 12px; padding: 12px; font: inherit; border: 0; border-radius: 8px; background: #c2571a; color: #fff; }
  .empty { color: #b3a898; }
</style>
