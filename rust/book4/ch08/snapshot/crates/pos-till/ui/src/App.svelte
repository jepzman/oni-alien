<script lang="ts">
  import { onDestroy, onMount, tick } from "svelte";
  import {
    addToCart, asCommandError, catalogue, checkout, clearCart, daySummary, hardwareInfo, onCatalogueChanged, onPrinter, removeLine, scan, setQuantity, checkUpdate, crashNotice, installUpdate, verifyJournal, voidInvoice, xReading, zReading,
    type BuyerInput, type CartView, type CheckoutView, type CommandError, type DaySummary, type HardwareInfo, type JournalCheck, type PrinterEvent, type ProductView, type ReadingView, type UpdateInfo,
  } from "./lib/api";

  let products = $state<ProductView[]>([]);
  let cart = $state<CartView | null>(null);
  let problem = $state<CommandError | null>(null);
  let typed = $state("");
  let receipt = $state<CheckoutView | null>(null);
  let printer = $state<PrinterEvent | null>(null);
  let today = $state<DaySummary | null>(null);
  let hardware = $state<HardwareInfo | null>(null);
  const noBuyer = (): BuyerInput => ({ business: false, name: "", address: "", tin: "" });
  let buyer = $state<BuyerInput>(noBuyer());
  let voidReason = $state("");
  let report = $state<ReadingView | null>(null); // an X or Z reading on screen
  let journal = $state<JournalCheck | null>(null);
  let update = $state<UpdateInfo | null>(null);
  let crashReport = $state<string | null>(null); // the last crash's report file, shown once

  // ANCHOR: update
  async function lookForUpdate() {
    try {
      update = await checkUpdate();
    } catch (error) {
      problem = asCommandError(error);
    }
  }
  // ANCHOR_END: update

  async function checkJournal() {
    try {
      journal = await verifyJournal();
    } catch (error) {
      problem = asCommandError(error);
    }
  }

  async function showReading(take: () => Promise<ReadingView>) {
    try {
      report = await take();
      problem = null;
    } catch (error) {
      problem = asCommandError(error);
    }
  }
  let voided = $state<string | null>(null); // the invoice number just voided

  // ANCHOR: void
  async function voidReceipt(number: string) {
    try {
      await voidInvoice(number, voidReason);
      voided = number;
      voidReason = "";
      today = await daySummary();
      problem = null;
    } catch (error) {
      problem = asCommandError(error);
    }
  }
  // ANCHOR_END: void
  let scanBox: HTMLInputElement;
  let stopListening: (() => void) | undefined;
  let stopCatalogue: (() => void) | undefined;

  // ANCHOR: listen
  onMount(async () => {
    stopListening = await onPrinter((event) => (printer = event)); // Rust pushes; the page just shows it
    stopCatalogue = await onCatalogueChanged(async () => (products = await catalogue())); // Book 4, chapter 5
    products = await catalogue();
    cart = await clearCart();
    today = await daySummary(); // from the database: survives a restart
    hardware = await hardwareInfo();
    crashReport = await crashNotice();
    scanBox.focus();
  });
  onDestroy(() => {
    stopListening?.();
    stopCatalogue?.();
  });
  // ANCHOR_END: listen

  // ANCHOR: pay
  async function pay() {
    try {
      receipt = await checkout(buyer); // returns once the sale is saved; printing carries on in the background
      buyer = noBuyer();
      cart = await clearCart();
      today = await daySummary();
      problem = null;
    } catch (error) {
      problem = asCommandError(error);
    }
  }
  // ANCHOR_END: pay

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
    {#if today}
      <p class="today">Today: {today.sales} {today.sales === 1 ? "sale" : "sales"} · ₱{today.total}
        {#if today.voids > 0}· {today.voids} {today.voids === 1 ? "void" : "voids"}{/if}
        {#if hardware}· {hardware.printer}, {hardware.receiptWidth} columns{/if}</p>
    {/if}
    <h1>Kape't Tinapay
      {#if printer}
        <span class="printer {printer.status}">
          {#if printer.status === "failed"}
            Invoice {printer.invoiceNumber} not printed: {printer.reason}
          {:else}
            {printer.status === "printing" ? "Printing" : "Printed"} invoice {printer.invoiceNumber}
          {/if}
        </span>
      {/if}
    </h1>
    {#if crashReport}
      <p class="crash" role="alert">
        The till stopped unexpectedly last time. Sales saved before then are safe.
        A report for the developer is in <code>{crashReport}</code>.
        <button class="light" onclick={() => (crashReport = null)}>OK</button>
      </p>
    {/if}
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
    <div class="readings">
      <button class="light" onclick={() => showReading(xReading)}>X reading</button>
      <button class="light" onclick={() => showReading(zReading)}>Z reading (end of day)</button>
      <button class="light" onclick={checkJournal}>Check journal</button>
      <button class="light" onclick={lookForUpdate}>Updates</button>
    </div>
    {#if update}
      <p class="update" role="status">
        {#if update.available}
          Version {update.available} is available (this is {update.current}). {update.notes}
          {#if update.canInstallNow}
            <button class="clear" onclick={() => installUpdate().catch((e) => (problem = asCommandError(e)))}>Install and restart</button>
          {:else}
            <em>It {update.reason}.</em>
          {/if}
        {:else}
          The till is up to date ({update.current}).
        {/if}
      </p>
    {/if}
    {#if journal}
      <p class="journal" class:broken={!journal.intact} role="status">{journal.message}</p>
    {/if}
  </section>

  <section class="cart">
    {#if report}
      <h2>{report.title}</h2>
      <pre class="receipt">{report.text}</pre>
      <button class="clear" onclick={() => { report = null; scanBox.focus(); }}>Close</button>
    {:else if receipt}
      <h2>Invoice {receipt.invoiceNumber} · ₱{receipt.total}</h2>
      <pre class="receipt">{receipt.receipt}</pre>
      {#if voided === receipt.invoiceNumber}
        <p class="voided">Invoice {receipt.invoiceNumber} is void. Its number stays used.</p>
      {:else}
        <div class="void">
          <input placeholder="Reason for voiding" aria-label="Reason for voiding" bind:value={voidReason} />
          <button class="secondary" onclick={() => receipt && voidReceipt(receipt.invoiceNumber)}>Void</button>
        </div>
      {/if}
      <button class="clear" onclick={() => { receipt = null; voided = null; scanBox.focus(); }}>Next customer</button>
    {:else}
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
      <!-- ANCHOR: buyer -->
      <fieldset class="buyer">
        <label><input type="checkbox" bind:checked={buyer.business} /> Business buyer (claims the VAT)</label>
        {#if buyer.business}
          <input placeholder="Registered name" aria-label="Buyer's registered name" bind:value={buyer.name} />
          <input placeholder="Address" aria-label="Buyer's address" bind:value={buyer.address} />
          <input placeholder="TIN, e.g. 987-654-321-00000" aria-label="Buyer's TIN" bind:value={buyer.tin} />
        {/if}
      </fieldset>
      <!-- ANCHOR_END: buyer -->
      <div class="actions">
        <button class="secondary" onclick={() => run(clearCart)}>Cancel sale</button>
        <button class="clear" onclick={pay}>Pay ₱{cart.total}</button>
      </div>
    {:else}
      <p class="empty">Scan or tap a product to start a sale.</p>
    {/if}
    {/if}
  </section>
</main>

<style>
  :global(body) { margin: 0; font-family: system-ui, sans-serif; background: #fbf8f3; color: #1e1b18; }
  main { display: grid; grid-template-columns: 3fr 2fr; height: 100vh; overflow: hidden; }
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
  .cart { background: #2b2622; color: #ece5dc; padding: 20px; display: flex; flex-direction: column; min-height: 0; }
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
  .today { margin: 0 0 4px; font-size: 13px; color: #5c544c; }
  .printer { margin-left: 12px; font-size: 13px; font-weight: 600; padding: 4px 10px; border-radius: 999px; vertical-align: middle; }
  .printer.printing { background: #fff4c2; color: #5a4a00; }
  .printer.printed { background: #e3f1e7; color: #2b6e45; }
  .printer.failed { background: #fbeadc; color: #8a3208; display: inline-block; margin: 6px 0 0; }
  .actions { display: grid; grid-template-columns: 1fr 2fr; gap: 10px; margin-top: 12px; }
  .actions .clear { margin-top: 0; }
  .secondary { padding: 12px; font: inherit; border: 1px solid #5c544c; border-radius: 8px; background: none; color: inherit; }
  .buyer { border: 0; padding: 0; margin: 10px 0 0; display: grid; gap: 6px; font-size: 13px; }
  .buyer input:not([type]) { font: inherit; padding: 7px 9px; border: 1px solid #5c544c; border-radius: 6px;
    background: #3a332e; color: inherit; }
  .void { display: grid; grid-template-columns: 1fr auto; gap: 8px; margin-top: 10px; }
  .void input { font: inherit; font-size: 13px; padding: 7px 9px; border: 1px solid #5c544c; border-radius: 6px;
    background: #3a332e; color: inherit; }
  .void .secondary { padding: 7px 14px; }
  .voided { margin: 10px 0 0; font-size: 13px; color: #f0b48a; }
  /* min-height: 0 lets the receipt shrink and scroll inside the panel, so the buttons below it stay on screen */
  .readings { display: flex; gap: 10px; margin-top: 16px; }
  .crash { margin: 0 0 12px; padding: 10px 12px; border-radius: 6px; background: #fbeadc; color: #8a3208; font-size: 14px; }
  .crash code { word-break: break-all; font-size: 12px; }
  .crash .light { display: block; margin-top: 8px; padding: 6px 14px; }
  .update { margin: 12px 0 0; padding: 10px 12px; border-radius: 6px; background: #fff4c2; color: #5a4a00; }
  .update em { display: block; margin-top: 4px; }
  .update .clear { display: block; margin-top: 8px; padding: 8px 14px; }
  .journal { margin: 12px 0 0; padding: 10px 12px; border-radius: 6px; background: #e3f1e7; color: #2b6e45; }
  .journal.broken { background: #8a3208; color: #fff; font-weight: 600; }
  .light { padding: 10px 14px; font: inherit; font-size: 14px; border: 1px solid #ddd3c6; border-radius: 8px;
    background: #fff; color: inherit; }
  .receipt { flex: 1; min-height: 0; overflow: auto; margin: 0; padding: 12px; background: #fbf8f3; color: #1e1b18; border-radius: 6px;
    font: 12px/1.35 ui-monospace, monospace; }
</style>
