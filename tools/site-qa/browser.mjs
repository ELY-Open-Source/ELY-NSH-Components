// Chrome through Playwright for the site checks: PLAYWRIGHT names the package, else a local install or the npx cache.
import { createRequire } from "node:module";
import { existsSync, readdirSync } from "node:fs";
import { join } from "node:path";

const require = createRequire(import.meta.url);

function locate() {
  if (process.env.PLAYWRIGHT) return process.env.PLAYWRIGHT;
  try { return require.resolve("playwright"); } catch { /* not installed here; try the npx cache */ }
  const caches = [process.env.LOCALAPPDATA && join(process.env.LOCALAPPDATA, "npm-cache", "_npx"), process.env.HOME && join(process.env.HOME, ".npm", "_npx")];
  for (const cache of caches.filter((c) => c && existsSync(c))) {
    for (const entry of readdirSync(cache)) {
      const found = join(cache, entry, "node_modules", "playwright");
      if (existsSync(found)) return found;
    }
  }
  throw new Error("Playwright not found: run `npx playwright --version` once or set PLAYWRIGHT to its folder");
}

export const { chromium } = require(locate());

/** A page in installed Chrome at `size` ("WxH"); widths under 600 get a phone's touch, scale and user agent. */
export async function open(browser, size, { scheme = "light", reduced = false } = {}) {
  const [width, height] = size.split("x").map(Number);
  const phone = width < 600;
  const context = await browser.newContext({ viewport: { width, height }, colorScheme: scheme, reducedMotion: reduced ? "reduce" : "no-preference",
    deviceScaleFactor: phone ? 2 : 1, hasTouch: phone, isMobile: phone });
  const page = await context.newPage();
  const errors = [];
  page.on("console", (m) => { if (m.type() === "error" || m.type() === "warning") errors.push(`${m.type()}: ${m.text()}`); });
  page.on("pageerror", (e) => errors.push(`pageerror: ${e.message}`));
  return { page, errors, close: () => context.close() };
}

/** Scrolls so sheet `id` sits under the top band. */
export const toSheet = (page, id, extra = 0) => page.evaluate(([id, extra]) => {
  const sheet = document.getElementById(id), band = parseFloat(getComputedStyle(document.documentElement).getPropertyValue("--band-t"));
  window.scrollTo({ top: sheet.getBoundingClientRect().top + scrollY - band + extra, behavior: "instant" });
}, [id, extra]);
