import { expect, open, test } from "nsh/test";

// `.omarchy/run.sh` switches this many official themes while the test waits.
const SWITCHES = 7;
const TITLE = "ELY NSH UI GALLERY";

test("omarchy: the app follows each theme set and keeps its state", async () => {
  const app = await open("../App.tsx", { storage: { page: "0001", theme: "omarchy" } });
  await app.waitFor("OMARCHY", { timeout: 30_000 });
  await app.press("CONFIRM ACTION");
  await app.waitFor("PRESSED: 1");
  await app.press("THEME HOOK: OFF");
  await app.waitFor("THEME HOOK: ON");
  for (let i = 1; i <= SWITCHES; i++) {
    const before = app.spanStyle(TITLE).color;
    await app.waitUntil(() => app.spanStyle(TITLE).color !== before, { timeout: 120_000 });
    console.log(`switch ${i} at ${Date.now()}: title ${app.spanStyle(TITLE).color}`);
    await app.screenshot(`.nsh/omarchy/${i}.png`);
    expect(app.shows("PRESSED: 1")).toBe(true);
  }
  await app.press("THEME HOOK: ON");
  await app.waitFor("THEME HOOK: OFF");
}, 900_000);
