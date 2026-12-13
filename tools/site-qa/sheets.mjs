// One screenshot per sheet, with the console errors: node tools/site-qa/sheets.mjs URL OUT WxH light|dark [--reduced] [--ids top,budget]
import { mkdirSync } from "node:fs";
import { chromium, open, toSheet } from "./browser.mjs";

const [url, out, size, scheme] = process.argv.slice(2);
const reduced = process.argv.includes("--reduced");
const at = process.argv.indexOf("--ids");
mkdirSync(out, { recursive: true });
const browser = await chromium.launch({ channel: "chrome" });
const { page, errors } = await open(browser, size, { scheme, reduced });
await page.goto(url, { waitUntil: "networkidle" });
await page.waitForTimeout(1200);
const ids = at > 0 ? process.argv[at + 1].split(",") : await page.evaluate(() => [...document.querySelectorAll("main > section")].map((s) => s.id));
for (const id of ids) {
  await toSheet(page, id);
  await page.waitForTimeout(2200);
  await page.screenshot({ path: `${out}/${id}-${size}-${scheme}${reduced ? "-reduced" : ""}.png` });
}
console.log(size, scheme, errors.length ? `\n  ${errors.join("\n  ")}` : "no console errors");
await browser.close();
