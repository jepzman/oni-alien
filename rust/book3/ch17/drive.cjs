// Book 3, chapter 17: signs the owner in and reads the reports page for December, as text and (with SHOTS) as a
// screenshot. Usage: node drive.cjs http://127.0.0.1:3000/   (CHROMIUM_PATH as in chapter 9)
const { chromium } = require("playwright");

(async () => {
  const path = process.env.CHROMIUM_PATH;
  const browser = await chromium.launch(path ? { executablePath: path } : {});
  const page = await browser.newPage({ viewport: { width: 900, height: 1300 }, deviceScaleFactor: 2 });
  await page.goto(process.argv[2]);
  await page.waitForLoadState("networkidle");
  await page.fill("input[name=username]", "olive");
  await page.fill("input[name=password]", "kape at dawn always");
  await page.click("button[type=submit]");
  await page.waitForSelector(".who");
  await page.click("text=Reports");
  await page.waitForSelector("table.statement");
  console.log("at", new URL(page.url()).pathname + new URL(page.url()).search);
  for (const table of await page.locator("table.statement").all()) {
    console.log(await table.locator("caption").innerText());
    for (const row of await table.locator("tr.total").allInnerTexts()) console.log("  " + row.replace(/\t/g, "  "));
  }
  if (process.env.SHOTS) await page.screenshot({ path: `${process.env.SHOTS}/ch17-reports.png`, fullPage: true });
  await browser.close();
})();
