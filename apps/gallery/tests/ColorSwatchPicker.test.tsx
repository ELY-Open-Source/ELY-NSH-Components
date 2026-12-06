import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("ColorSwatchPicker", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "ColorSwatchPicker" } } });
    await app.waitFor("label:Color");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./selects.tsx", opts("ColorSwatchPicker"));
    expect(app.shows("role:radio[None]")).toBe(true);
    await app.keyboard.press("tab");
    await app.keyboard.press("right");
    await app.waitFor("text:color=#5b5e63");
    await app.press("role:radio[Orange]");
    await app.waitFor("text:color=#c2683a");
  });
});
