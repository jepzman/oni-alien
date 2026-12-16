// Book 3, chapter 12: a manager changes a price and adds a product through the web app's forms; a cashier tries
// to; and the price form is used once more with JavaScript turned off.
// Usage: node drive.cjs http://127.0.0.1:3000/   (CHROMIUM_PATH and SHOTS as in chapter 10)
const { chromium } = require("playwright");

const text = async (page, selector) => (await page.innerText(selector)).replace(/\s*\n\s*/g, " · ").trim();

(async () => {
  const url = process.argv[2];
  const path = process.env.CHROMIUM_PATH;
  const browser = await chromium.launch(path ? { executablePath: path } : {});
  const shot = async (page, name) =>
    process.env.SHOTS && page.screenshot({ path: `${process.env.SHOTS}/${name}.png` });
  const signIn = async (context, username, password) => {
    const page = await context.newPage();
    await page.goto(url);
    await page.waitForLoadState("networkidle"); // hydrated
    await page.fill("input[name=username]", username);
    await page.fill("input[name=password]", password);
    await page.click("button[type=submit]");
    await page.waitForSelector(".who");
    return page;
  };
  const options = { viewport: { width: 900, height: 520 }, deviceScaleFactor: 2 };

  // ANCHOR: manager
  const manager = await browser.newContext(options);
  const page = await signIn(manager, "ana", "ensaymada at seven");
  console.log("ana →", await page.textContent(".who"), "· links:", (await page.locator(".toolbar a").allInnerTexts()).join(", "));
  await page.click("text=Ground coffee 250 g");
  await page.waitForSelector("h2");
  console.log("clicked a name →", new URL(page.url()).pathname, "·", await page.textContent("h2"), "·", await text(page, ".price-check"));
  for (const typed of ["4o5", "405"]) {
    await page.fill("input[name=price]", typed);
    const disabled = await page.isDisabled(".price-form button");
    console.log(`typed ${typed.padEnd(4)} → ${await text(page, ".hint")}${disabled ? " (button disabled)" : ""}`);
  }
  await shot(page, "ch12-price-form");
  await page.click(".price-form button");
  await page.waitForSelector(".outcome:not(:empty)");
  console.log("sent →", await text(page, ".outcome"), "· page now:", await text(page, ".price-check"));

  await page.goto(url + "products/new");
  await page.waitForLoadState("networkidle");
  await page.fill("input[name=barcode]", "48010");
  await page.fill("input[name=name]", "Polvoron, 6 pcs");
  await page.fill("input[name=price]", "-60");
  console.log("new product, as typed →", (await page.locator(".product-form .refused").allInnerTexts()).filter(Boolean).join(" · "));
  await shot(page, "ch12-new-product");
  await page.fill("input[name=barcode]", "4801000000085");
  await page.fill("input[name=price]", "60");
  await page.click(".product-form button");
  await page.waitForURL(/4801000000085/);
  console.log("added →", new URL(page.url()).pathname, "·", await page.textContent("h2"), "·", await text(page, ".price-check"));
  await page.goto(url + "products/new");
  await page.waitForLoadState("networkidle");
  await page.fill("input[name=barcode]", "4801000000085");
  await page.fill("input[name=name]", "Polvoron again");
  await page.fill("input[name=price]", "60");
  await page.click(".product-form button");
  await page.waitForSelector(".product-form .refused[role=alert]:not(:empty)");
  console.log("same barcode again →", await page.textContent(".product-form .refused[role=alert]"));
  // ANCHOR_END: manager

  // ANCHOR: cashier
  const cashier = await browser.newContext(options);
  const ben = await signIn(cashier, "ben", "pandesal at six");
  console.log("ben →", await ben.textContent(".who"), "· links:", (await ben.locator(".toolbar a").count()) || "none");
  await ben.click("text=Ground coffee 250 g");
  await ben.waitForSelector("h2");
  console.log("ben's product page → price form:", (await ben.locator(".price-form").count()) ? "shown" : "not shown");
  const direct = await ben.evaluate(async () => {
    const r = await fetch("/api/set-price", { method: "POST", body: new URLSearchParams({ barcode: "4801000000061", price: "1" }) });
    return `${r.status} ${await r.text()}`;
  });
  console.log("ben calls /api/set-price himself →", direct);
  // ANCHOR_END: cashier

  // ANCHOR: no_js
  const plain = await browser.newContext({ javaScriptEnabled: false, storageState: await manager.storageState() });
  const noJs = await plain.newPage();
  await noJs.goto(url + "products/4801000000061");
  await noJs.fill("input[name=price]", "410");
  await noJs.click(".price-form button"); // a plain form post, then wherever the server sends the browser
  await noJs.waitForLoadState();
  console.log("without JavaScript → sent, now at", new URL(noJs.url()).pathname, "·", await text(noJs, ".price-check"));
  // ANCHOR_END: no_js
  await browser.close();
})();
