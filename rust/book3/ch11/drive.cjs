// Book 3, chapter 11: uses the full-stack back office in headless Chromium, then looks at what the server sent:
// the calls the page makes after a reload, and the same page with JavaScript turned off.
// Usage: node drive.cjs http://127.0.0.1:3000/   (CHROMIUM_PATH as in chapter 10)
const { chromium } = require("playwright");

const rows = async (page) => (await page.locator("tbody tr").allInnerTexts()).map((r) => "  " + r.replace(/\t/g, " | "));

(async () => {
  const url = process.argv[2];
  const path = process.env.CHROMIUM_PATH;
  const browser = await chromium.launch(path ? { executablePath: path } : {});
  const context = await browser.newContext({ viewport: { width: 900, height: 440 }, deviceScaleFactor: 2 });
  const page = await context.newPage();
  const calls = [];
  page.on("request", (r) => new URL(r.url()).pathname.startsWith("/api/") && calls.push(new URL(r.url()).pathname));
  await page.goto(url);
  await page.waitForLoadState("networkidle"); // the Wasm has loaded and hydrated the form

  await page.fill("input[name=username]", "ana");
  await page.fill("input[name=password]", "a wrong guess");
  await page.click("button[type=submit]");
  await page.waitForSelector(".refused");
  console.log("wrong password →", await page.textContent(".refused"));
  await page.fill("input[name=password]", "ensaymada at seven");
  await page.click("button[type=submit]");
  await page.waitForSelector("tbody tr");
  console.log("signed in →", await page.textContent(".who"));
  await page.locator("input[type=search]").pressSequentially("coffee");
  await page.waitForFunction(() => document.querySelectorAll("tbody tr").length === 2);
  await page.click("text=Ground coffee 250 g");
  console.log("price check →", (await page.innerText(".price-check")).replace(/\n+/g, " · "));
  console.log("server functions called:", [...new Set(calls)].join(", "));

  calls.length = 0;
  await page.reload();
  await page.waitForLoadState("networkidle");
  console.log(`after reload → ${await page.textContent(".who")}, ${await page.locator("tbody tr").count()} rows,`,
    `${calls.length} server function calls`);

  // The same cookie, no JavaScript at all: only what the server rendered.
  const plain = await browser.newContext({ javaScriptEnabled: false, storageState: await context.storageState() });
  const noJs = await plain.newPage();
  await noJs.goto(url);
  console.log(`without JavaScript → ${await noJs.textContent(".who")}, ${await noJs.locator("tbody tr").count()} rows:`);
  console.log((await rows(noJs)).slice(0, 3).join("\n"), "\n  …");
  await browser.close();
})();
