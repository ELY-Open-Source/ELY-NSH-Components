import { describe, open, test } from "nsh/test";

const opts = { platform: "macos" as const, width: 900, height: 900, storage: { only: "CurveEditor" } };

describe("CurveEditor", () => {
  test("role, label and keyboard: Tab focuses the curve, Up raises the middle point, PageDown picks the last", async () => {
    const app = await open("./editors.tsx", opts);
    await app.waitFor("role:adjustable[Probe curve]");
    await app.keyboard.press("tab");
    await app.keyboard.press("up");
    await app.waitFor("text:got=curve:0.00,0.51,1.00");
    await app.keyboard.press("pagedown");
    await app.keyboard.press("shift+down");
    await app.waitFor("text:got=curve:0.00,0.51,0.90");
  });

  test("the gallery demo mounts", async () => {
    const app = await open("./stage.tsx", { storage: { demo: "CurveEditor" } });
    await app.waitFor("label:/^Fade curve/");
  });
});
