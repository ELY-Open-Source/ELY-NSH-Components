import { expect, open, test } from "nsh/test";
import { run } from "process";

// Official Omarchy themes, dark and light alternating, ending on the machine's own tokyo-night.
const THEMES = ["catppuccin", "catppuccin-latte", "gruvbox", "flexoki-light", "nord", "rose-pine", "tokyo-night"];
const TITLE = "ELY NSH UI GALLERY";
const HOOK = 'test -f "$HOME/.config/omarchy/hooks/theme-set.d/90-ely-nsh-ui"';

test("omarchy: the app follows each theme set and keeps its state", async () => {
  const app = await open("../App.tsx", { storage: { page: "0001", theme: "omarchy" } });
  await app.waitFor("OMARCHY", { timeout: 30_000 });
  await app.press("CONFIRM ACTION");
  await app.waitFor("PRESSED: 1");
  for (const theme of THEMES) {
    const before = app.spanStyle(TITLE).color;
    const set = await run("omarchy-theme-set", [theme], { timeoutMs: 120_000 });
    expect(set.code).toBe(0);
    await app.waitUntil(() => app.spanStyle(TITLE).color !== before, { timeout: 2_000 });
    console.log(`theme ${theme}: title ${app.spanStyle(TITLE).color}`);
    await app.screenshot(`.nsh/omarchy/${theme}.png`);
    expect(app.shows("PRESSED: 1")).toBe(true);
  }
  await app.press("THEME HOOK: OFF");
  await app.waitFor("THEME HOOK: ON");
  expect((await run("sh", ["-c", HOOK])).code).toBe(0);
  await app.press("THEME HOOK: ON");
  await app.waitFor("THEME HOOK: OFF");
  expect((await run("sh", ["-c", HOOK])).code).toBe(1);
}, 900_000);
