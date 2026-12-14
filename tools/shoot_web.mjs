// Shoots web snapshots directly from the packaged WASM gallery (workaround for crates.io nsh-testing 0.9.0 L35).
import fs from "node:fs";
import http from "node:http";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "./site-qa/browser.mjs";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const OPENED = { "0181": ["DELETE RECORD", "CANCEL"], "0392": ["CLOSE POSITION", "CANCEL"] };
const SCHEMES = ["light", "dark"];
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
    jobs: 1,
    pages: null,
  };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === "--gallery") opts.gallery = path.resolve(argv[++i]);
    else if (a === "--out") opts.out = path.resolve(argv[++i]);
    else if (a === "--themes") opts.themes = true;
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

async function shootPage(browser, baseUrl, pageRec, themes, opts) {
  const ctx = await browser.newContext({
    viewport: { width: 390, height: 844 },
    deviceScaleFactor: 1,
    colorScheme: "light",
    reducedMotion: "reduce",
  });
  const page = await ctx.newPage();
  const errors = [];
  page.on("pageerror", (e) => errors.push(String(e)));
  try {
    await page.addInitScript(({ num, theme }) => {
      localStorage.setItem("nsh:dev.ely.nsh.gallery:page", num);
      localStorage.setItem("nsh:dev.ely.nsh.gallery:theme", theme);
    }, { num: pageRec.number, theme: themes[0].id });
    await page.goto(`${baseUrl}#${pageRec.number}`, { waitUntil: "domcontentloaded", timeout: 60000 });
    const title = `${pageRec.number} ${pageRec.name}`.toUpperCase();
    await page.getByText(title, { exact: true }).nth(1).waitFor({ timeout: 45000 });
    const opened = OPENED[pageRec.number];
    if (opened) {
      await page.getByRole("button", { name: opened[0] }).first().click();
      await page.getByRole("button", { name: opened[1] }).first().waitFor({ timeout: 10000 });
    }
    if (!opts.themes) {
      await page.waitForTimeout(300);
      await page.screenshot({ path: path.join(opts.out, `${themes[0].id}-light`, `${pageRec.number}.png`) });
    } else {
      for (const scheme of SCHEMES) {
        await page.emulateMedia({ colorScheme: scheme });
        for (const t of themes) {
          await page.getByRole("button", { name: t.name, exact: true }).first().click();
          await page.waitForTimeout(150);
          await page.screenshot({ path: path.join(opts.out, `${t.id}-${scheme}`, `${pageRec.number}.png`) });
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
  const folders = opts.themes ? SCHEMES.flatMap((s) => themes.map((t) => `${t.id}-${s}`)) : [`${themes[0].id}-light`];
  for (const f of folders) fs.mkdirSync(path.join(opts.out, f), { recursive: true });

  const { server, port } = await serve(opts.gallery);
  const baseUrl = `http://127.0.0.1:${port}/`;
  const browser = await chromium.launch({ channel: "chrome", headless: true });
  let next = 0;
  let done = 0;
  try {
    const worker = async () => {
      while (next < pages.length) {
        const rec = pages[next++];
        await shootPage(browser, baseUrl, rec, themes, opts);
        done++;
        if (done % 50 === 0 || done === pages.length) {
          console.log(`web snapshots: ${done}/${pages.length}`);
        }
      }
    };
    await Promise.all(Array.from({ length: Math.min(opts.jobs, pages.length) }, worker));
  } finally {
    await browser.close();
    server.close();
  }
}

main().catch((err) => {
  console.error(err);
  process.exit(1);
});
