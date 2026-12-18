// Book 3, chapter 10: uses the back office's web app in headless Chromium as a manager would, and prints what the
// page shows at each step. Usage: node drive.cjs http://127.0.0.1:8080/
// CHROMIUM_PATH names a browser other than Playwright's own; SHOTS=<folder> also saves screenshots there.
const { chromium } = require("playwright");

const rows = async (page) => (await page.locator("tbody tr").allInnerTexts()).map((r) => "  " + r.replace(/\t/g, " | "));

(async () => {
  const path = process.env.CHROMIUM_PATH;
  const browser = await chromium.launch(path ? { executablePath: path } : {});
  const page = await browser.newPage({ viewport: { width: 900, height: 440 }, deviceScaleFactor: 2 });
  const shot = async (name) => process.env.SHOTS && page.screenshot({ path: `${process.env.SHOTS}/${name}.png` });
  await page.goto(process.argv[2]);

  await page.fill("input[name=username]", "ana");
  await page.fill("input[name=password]", "a wrong guess");
  await page.click("button[type=submit]");
  console.log("wrong password →", await page.textContent(".refused"));
  await shot("ch10-sign-in");

  await page.fill("input[name=password]", "ensaymada at seven");
  await page.click("button[type=submit]");
  await page.waitForSelector("tbody tr");
  console.log("signed in →", await page.textContent(".who"));
  console.log(`${await page.locator("tbody tr").count()} products:`);
  console.log((await rows(page)).join("\n"));

  await page.locator("input[type=search]").pressSequentially("coffee");
  await page.waitForFunction(() => document.querySelectorAll("tbody tr").length === 2);
  console.log('search "coffee":');
  console.log((await rows(page)).join("\n"));

  await page.click("text=Ground coffee 250 g");
  console.log("price check →", (await page.innerText(".price-check")).replace(/\n+/g, " · "));
  await shot("ch10-catalogue");

  await page.reload(); // the session cookie is still there: no sign-in this time
  await page.waitForSelector("tbody tr");
  console.log("after reload →", await page.textContent(".who"));
  await browser.close();
})();
