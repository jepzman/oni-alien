// Book 4, chapter 9: a manager changes a price in the back office's web app, in a real browser; the session then has
// the till pull it. Usage: node drive.cjs http://127.0.0.1:3000/ 165   (CHROMIUM_PATH as in Book 3, chapter 10)
const { chromium } = require("playwright");

(async () => {
  const [url, price] = process.argv.slice(2);
  const path = process.env.CHROMIUM_PATH;
  const browser = await chromium.launch(path ? { executablePath: path } : {});
  const page = await (await browser.newContext()).newPage();
  // ANCHOR: drive
  await page.goto(url);
  await page.waitForLoadState("networkidle"); // hydrated: the page's WebAssembly has taken over
  await page.fill("input[name=username]", "ana");
  await page.fill("input[name=password]", "ensaymada at seven");
  await page.click("button[type=submit]");
  await page.waitForSelector(".who"); // wait for what the person would wait for, never for a number of seconds
  await page.click("text=Cappuccino 12 oz");
  await page.waitForSelector(".price-form");
  await page.fill("input[name=price]", price);
  await page.click(".price-form button");
  await page.waitForSelector(".outcome:not(:empty)");
  console.log("web app:", (await page.textContent(".outcome")).trim());
  // ANCHOR_END: drive
  await browser.close();
})();
