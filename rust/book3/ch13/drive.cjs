// Book 3, chapter 13: types into the TypeScript page and prints what the Rust rules answered.
// Usage: node drive.cjs http://127.0.0.1:3093/   (CHROMIUM_PATH as in chapter 9)
const { chromium } = require("playwright");

(async () => {
  const path = process.env.CHROMIUM_PATH;
  const browser = await chromium.launch(path ? { executablePath: path } : {});
  const page = await browser.newPage();
  await page.goto(process.argv[2]);
  await page.waitForLoadState("networkidle");
  for (const [typed, vat] of [["395", "V"], ["395", "E"], ["1,120.50", "V"], ["12.345", "V"], ["-5", "V"]]) {
    await page.selectOption("#vat", vat);
    await page.fill("#price", typed);
    console.log(`${typed.padEnd(9)} ${vat} → ${await page.textContent("#result")}`);
  }
  await browser.close();
})();
