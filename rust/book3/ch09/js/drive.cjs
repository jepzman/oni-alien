// Book 3, chapter 9: opens the price page in headless Chromium, types prices as a manager would, and prints what
// the page shows. Usage: node drive.cjs http://127.0.0.1:3090/
// CHROMIUM_PATH, if set, names the browser to use instead of the one Playwright downloaded.
const { chromium } = require("playwright");

(async () => {
  const path = process.env.CHROMIUM_PATH;
  const browser = await chromium.launch(path ? { executablePath: path } : {});
  const page = await browser.newPage();
  await page.goto(process.argv[2]);
  await page.waitForFunction(() => document.querySelector("#breakdown").textContent === "Type a price.");
  for (const typed of ["112", "1,234.50", "12.345"]) {
    await page.fill("#price", ""); // clear the field, then type key by key
    await page.locator("#price").pressSequentially(typed);
    console.log(`${typed.padEnd(9)} → ${await page.textContent("#breakdown")}`);
  }
  await browser.close();
})();
