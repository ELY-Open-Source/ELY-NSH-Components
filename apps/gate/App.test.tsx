import { describe, expect, open, test } from "nsh/test";
import { openOn } from "./tests/open";

/** The row a market symbol names (base-36 digits), or -1 for any other text. */
const rowOf = (text: string) => (/^S[0-9A-Z]{3}$/.test(text) ? parseInt(text.slice(1), 36) : -1);

describe("pointer", () => {
  test("opens the gate with its knobs, scopes and faders", async () => {
    const app = await open("./App.tsx");
    expect(app.shows("id:gate")).toBe(true);
    for (const label of ["GAIN", "STEP", "CUTOFF", "SINE", "HARMONIC", "SEND", "LEVEL", "MASTER", "MARKET DATA"]) {
      expect(app.shows(`label:${label}`)).toBe(true);
    }
    expect(app.count("role:image")).toBe(2);
  });

  test("the dialog opens and Escape closes it on a desktop", async () => {
    const app = await openOn("desktop", "./App.tsx", { width: 1200, height: 800 });
    if (!app) return;
    await app.press("role:button[Bounce]");
    await app.waitFor("text:Bounce session");
    expect(app.shows("text:Bounce Night drive to a single stereo file.")).toBe(true);
    await app.keyboard.press("escape");
    await app.waitFor("text:Bounce session", { state: "gone" });
  });

  test("a phone's dialog sheet closes when swiped down", async () => {
    const app = await openOn("phone", "./App.tsx");
    if (!app) return;
    await app.press("role:button[Bounce]");
    await app.waitFor("text:Bounce session");
    await app.drag("text:Bounce session", { x: 0, y: 200 });
    await app.waitFor("text:Bounce session", { state: "gone" });
  });

  test("a fader's cap follows the finger one to one", async () => {
    const app = await open("./tests/fader.tsx");
    await app.drag("label:F", { x: 0, y: -40 });
    await app.waitFor("text:65");
  });

  test("a fader stops at its top", async () => {
    const app = await open("./tests/fader.tsx");
    await app.drag("label:F", { x: 0, y: -400 });
    await app.waitFor("text:100");
  });

  test("a knob dragged up settles on the detent it reached", async () => {
    const app = await open("./tests/knob.tsx");
    await app.drag("label:K", { x: 0, y: -48 });
    await app.waitFor("text:60");
  });


  test("a knob dragged down past its end stops at the minimum", async () => {
    const app = await open("./tests/knob.tsx");
    await app.drag("label:K", { x: 0, y: 400 });
    await app.waitFor("text:0");
  });

  test("the market table scrolls past its first rows", async () => {
    const app = await open("./tests/market.tsx", { width: 1200, height: 800 });
    await app.scroll("label:MARKET DATA", 2400);
    await app.waitFor("text:S000", { state: "gone" });
    await app.waitUntil(() => app.texts().some((t) => rowOf(t) >= 40));
  });
});

describe("keyboard", () => {
  test("Tab lands on the dialog's first control, not its backdrop, and Escape closes it", async () => {
    const app = await openOn("desktop", "./tests/dialog.tsx");
    if (!app) return;
    await app.keyboard.press("tab");
    await app.keyboard.press("up");
    await app.waitFor("text:v=11");
    await app.keyboard.press("escape");
    await app.waitFor("text:closed");
    await app.waitFor("text:v=11", { state: "gone" });
  });

  test("a focused fader steps a page with Page Down", async () => {
    const app = await openOn("desktop", "./tests/fader.tsx");
    if (!app) return;
    await app.keyboard.press("tab");
    await app.keyboard.press("pagedown");
    await app.waitFor("text:30");
  });

  test("decimal steps reach the app exactly and max stays reachable off the grid", async () => {
    const app = await openOn("desktop", "./tests/knob-ranges.tsx");
    if (!app) return;
    await app.keyboard.press("tab");
    for (let i = 0; i < 3; i++) await app.keyboard.press("up");
    await app.waitFor("text:t=0.3");
    await app.keyboard.press("tab");
    await app.keyboard.press("end");
    await app.waitFor("text:s=6");
  });

  test("End pages the table to its 100,000th row and Home back to the first", async () => {
    const app = await openOn("desktop", "./tests/market.tsx", { width: 1200, height: 800 });
    if (!app) return;
    await app.press("text:S003");
    await app.keyboard.press("end");
    await app.waitFor("text:99999");
    await app.keyboard.press("home");
    await app.waitFor("text:S000");
  });

  test("arrow keys step a focused knob", async () => {
    const app = await openOn("desktop", "./tests/knob.tsx");
    if (!app) return;
    await app.keyboard.press("tab");
    await app.keyboard.press("up");
    await app.waitFor("text:50");
    await app.keyboard.press("end");
    await app.waitFor("text:100");
  });
});
