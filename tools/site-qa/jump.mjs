// Follows an in-page link right after load and prints where its sheet lands: node tools/site-qa/jump.mjs URL "#themes" WxH [delay ms]
import { chromium, open } from "./browser.mjs";

const [url, hash, size, delay = "60"] = process.argv.slice(2);
const browser = await chromium.launch({ channel: "chrome" });
const { page, errors } = await open(browser, size);
await page.goto(url, { waitUntil: "domcontentloaded" });
await page.waitForTimeout(+delay);
await page.evaluate((hash) => {
  const link = Object.assign(document.createElement("a"), { href: hash });
  document.body.append(link);
  link.click();
}, hash);
await page.waitForTimeout(3500);
const landed = await page.evaluate((hash) => ({
  top: Math.round(document.querySelector(hash).getBoundingClientRect().top),
  band: parseFloat(getComputedStyle(document.documentElement).getPropertyValue("--band-t")),
  focus: document.activeElement?.id || document.activeElement?.tagName,
}), hash);
console.log(size, hash, JSON.stringify(landed), errors.join("; "));
await browser.close();
