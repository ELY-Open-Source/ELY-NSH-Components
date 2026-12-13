// The social card site/og.png: the first sheet at 1200x630, light, settled. node tools/site-qa/og.mjs URL site/og.png
import { chromium, open } from "./browser.mjs";

const [url, out] = process.argv.slice(2);
const browser = await chromium.launch({ channel: "chrome" });
const { page } = await open(browser, "1200x630", { reduced: true });
await page.goto(url, { waitUntil: "networkidle" });
await page.waitForTimeout(1500);
await page.screenshot({ path: out });
await browser.close();
