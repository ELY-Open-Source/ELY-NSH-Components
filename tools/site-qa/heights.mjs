// Each sheet's height from 50 ms to 2.5 s after load; a sheet that still grows moves every link below it: node tools/site-qa/heights.mjs URL [WxH]
import { chromium, open } from "./browser.mjs";

const [url, size = "1440x900"] = process.argv.slice(2);
const browser = await chromium.launch({ channel: "chrome" });
const { page } = await open(browser, size);
await page.goto(url, { waitUntil: "commit" });
let previous = 0;
for (const at of [50, 150, 300, 600, 1200, 2500]) {
  await page.waitForTimeout(at - previous);
  previous = at;
  console.log(at, await page.evaluate(() => [...document.querySelectorAll("main > section")].map((s) => `${s.id}:${Math.round(s.getBoundingClientRect().height)}`).join(" ")));
}
await browser.close();
