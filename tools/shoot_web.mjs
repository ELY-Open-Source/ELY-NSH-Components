// Shoots web snapshots directly from the packaged WASM gallery (workaround for crates.io nsh-testing 0.9.0 L35).
import fs from "node:fs";
import http from "node:http";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "./site-qa/browser.mjs";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const OPENED = JSON.parse(fs.readFileSync(path.join(ROOT, ".snapshots", "opened.json"), "utf-8"));
const STORAGE_PREFIX = "nsh:dev.ely.nsh.gallery:";
const SCHEMES = ["light", "dark"];
const STILL_GAP = 250;
const STILL_TRIES = 8;
const MIME = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".mjs": "text/javascript; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".wasm": "application/wasm",
  ".json": "application/json",
  ".svg": "image/svg+xml",
  ".png": "image/png",
  ".woff2": "font/woff2",
  ".ttf": "font/ttf",
  ".mp4": "video/mp4",
  ".wav": "audio/wav",
  ".bin": "application/octet-stream",
  ".webmanifest": "application/manifest+json",
};

function parseArgs(argv) {
  const opts = {
    gallery: path.join(ROOT, ".nsh", "site", "ELY NSH UI GALLERY"),
    out: path.join(ROOT, ".nsh", "snapshots", "run"),
    themes: false,
    trial: false,
    jobs: 1,
    pages: null,
  };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === "--gallery") opts.gallery = path.resolve(argv[++i]);
    else if (a === "--out") opts.out = path.resolve(argv[++i]);
    else if (a === "--themes") opts.themes = true;
    else if (a === "--trial") opts.trial = true;
    else if (a === "--jobs") opts.jobs = Math.max(1, Number(argv[++i]) || 1);
    else if (a === "--pages") opts.pages = new Set(argv[++i].split(",").map((s) => s.trim()).filter(Boolean));
    else throw new Error(`unknown argument: ${a}`);
  }
  return opts;
}

function serve(galleryDir) {
  const server = http.createServer((req, res) => {
    const clean = (req.url || "/").split("?")[0].split("#")[0];
    const rel = clean === "/" ? "index.html" : decodeURIComponent(clean.replace(/^\/+/, ""));
    const file = path.join(galleryDir, rel);
    if (!file.startsWith(galleryDir) || !fs.existsSync(file) || fs.statSync(file).isDirectory()) {
      res.writeHead(404);
      res.end("not found");
      return;
    }
    const ext = path.extname(file);
    res.writeHead(200, { "Content-Type": MIME[ext] || "application/octet-stream" });
    fs.createReadStream(file).pipe(res);
  });
  return new Promise((resolve) => server.listen(0, "127.0.0.1", () => resolve({ server, port: server.address().port })));
}

async function waitPaint(page, ms) {
  await page.evaluate(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))));
  if (ms > 0) await page.waitForTimeout(ms);
}

// Shoots once two shots in a row are the same; a page that keeps moving (video, live data) is shot after `STILL_TRIES`.
async function shootStill(page, file) {
  let last = await page.screenshot();
  for (let i = 0; i < STILL_TRIES; i++) {
    await page.waitForTimeout(STILL_GAP);
    const next = await page.screenshot();
    const still = next.equals(last);
    last = next;
    if (still) break;
  }
  fs.writeFileSync(file, last);
}

async function openContext(browser, baseUrl, pageRec, themeId, scheme) {
  const ctx = await browser.newContext({
    viewport: { width: 390, height: 844 },
    deviceScaleFactor: 1,
    colorScheme: scheme,
  });
  const page = await ctx.newPage();
  const errors = [];
  page.on("pageerror", (e) => errors.push(String(e)));
  await page.addInitScript(({ prefix, num, theme }) => {
    localStorage.setItem(prefix + "page", num);
    localStorage.setItem(prefix + "theme", theme);
  }, { prefix: STORAGE_PREFIX, num: pageRec.number, theme: themeId });
  await page.goto(`${baseUrl}#${pageRec.number}`, { waitUntil: "domcontentloaded", timeout: 60000 });
  const title = `${pageRec.number} ${pageRec.name}`.toUpperCase();
  const heading = page.getByText(title, { exact: true }).nth(1);
  await heading.waitFor({ timeout: 45000 });
  // The demo is a chunk of its own, mounted after the heading once it loads.
  await page.waitForFunction((el) => el.parentElement.nextElementSibling !== null, await heading.elementHandle(), { timeout: 45000 });
  await page.waitForLoadState("networkidle", { timeout: 10000 }).catch(() => {});
  return { ctx, page, errors };
}

async function openModal(page, opened) {
  await page.getByRole("button", { name: opened[0] }).first().click();
  await page.getByRole("button", { name: opened[1] }).first().waitFor({ timeout: 10000 });
  await page.evaluate(() => {
    if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
  });
  await page.mouse.move(0, 0);
}

async function shootModalThemes(browser, baseUrl, pageRec, themes, opts, opened) {
  // Reload per theme so modal demos keep clean initial background state and avoid inert theme-bar occlusion.
  for (const scheme of SCHEMES) {
    for (const t of themes) {
      const { ctx, page, errors } = await openContext(browser, baseUrl, pageRec, t.id, scheme);
      try {
        await openModal(page, opened);
        await waitPaint(page, 400);
        if (!opts.trial) {
          await shootStill(page, path.join(opts.out, `${t.id}-${scheme}`, `${pageRec.number}.png`));
        }
        if (errors.length) throw new Error(`pageerror on ${pageRec.number} (${t.id}-${scheme}): ${errors.join("; ")}`);
      } finally {
        await ctx.close();
      }
    }
  }
}

async function shootPage(browser, baseUrl, pageRec, themes, opts) {
  const opened = OPENED[pageRec.number];
  if (opened && opts.themes) {
    await shootModalThemes(browser, baseUrl, pageRec, themes, opts, opened);
    return;
  }
  const { ctx, page, errors } = await openContext(browser, baseUrl, pageRec, themes[0].id, "light");
  try {
    if (opened) await openModal(page, opened);
    if (!opts.themes) {
      if (opts.trial && !opened) {
        const bar = page.getByTestId("themes");
        await bar.getByRole("button", { name: themes[0].name, exact: true }).click({ trial: true, timeout: 5000 });
        await bar.getByRole("button", { name: themes[themes.length - 1].name, exact: true }).click({ trial: true, timeout: 5000 });
      }
      await waitPaint(page, opts.trial ? 0 : (opened ? 400 : 300));
      if (!opts.trial) {
        await shootStill(page, path.join(opts.out, `${themes[0].id}-light`, `${pageRec.number}.png`));
      }
    } else {
      const bar = page.getByTestId("themes");
      await bar.getByRole("button", { name: themes[0].name, exact: true }).click({ trial: true, timeout: 5000 });
      await page.mouse.move(0, 0);
      for (const scheme of SCHEMES) {
        await page.emulateMedia({ colorScheme: scheme });
        for (const t of themes) {
          const btn = bar.getByRole("button", { name: t.name, exact: true });
          await btn.evaluate((el) => el.click());
          await page.waitForFunction(
            ({ key, want }) => localStorage.getItem(key) === want,
            { key: STORAGE_PREFIX + "theme", want: t.id },
            { timeout: 5000 },
          );
          await waitPaint(page, 150);
          if (!opts.trial) {
            await shootStill(page, path.join(opts.out, `${t.id}-${scheme}`, `${pageRec.number}.png`));
          }
        }
      }
    }
    if (errors.length) throw new Error(`pageerror on ${pageRec.number}: ${errors.join("; ")}`);
  } finally {
    await ctx.close();
  }
}

async function main() {
  const opts = parseArgs(process.argv.slice(2));
  if (!fs.existsSync(path.join(opts.gallery, "index.html"))) {
    throw new Error(`packaged web gallery missing at ${opts.gallery}; run: nsh package --target web -o .nsh/site`);
  }
  const manifest = JSON.parse(fs.readFileSync(path.join(ROOT, "manifest.json"), "utf-8"));
  const themes = JSON.parse(fs.readFileSync(path.join(ROOT, "themes", "index.json"), "utf-8"));
  const pages = manifest.filter((r) => r.demo !== null && (!opts.pages || opts.pages.has(r.number)));
  if (!pages.length) throw new Error("no matching gallery pages to shoot");
  if (!opts.trial) {
    const folders = opts.themes ? SCHEMES.flatMap((s) => themes.map((t) => `${t.id}-${s}`)) : [`${themes[0].id}-light`];
    for (const f of folders) fs.mkdirSync(path.join(opts.out, f), { recursive: true });
  }

  const { server, port } = await serve(opts.gallery);
  const baseUrl = `http://127.0.0.1:${port}/`;
  const browser = await chromium.launch({ channel: "chrome", headless: true });
  let next = 0;
  let done = 0;
  const failures = [];
  try {
    const worker = async () => {
      while (next < pages.length) {
        const rec = pages[next++];
        try {
          await shootPage(browser, baseUrl, rec, themes, opts);
        } catch (err) {
          failures.push({ page: rec.number, name: rec.name, error: String(err?.message || err) });
        }
        done++;
        if (done % 50 === 0 || done === pages.length) {
          console.log(`web snapshots: ${done}/${pages.length} (failures=${failures.length})`);
        }
      }
    };
    await Promise.all(Array.from({ length: Math.min(opts.jobs, pages.length) }, worker));
  } finally {
    await browser.close();
    server.close();
  }
  if (failures.length) {
    for (const f of failures) console.error(`FAIL ${f.page} ${f.name}: ${f.error}`);
    process.exit(1);
  }
}

main().catch((err) => {
  console.error(err);
  process.exit(1);
});
