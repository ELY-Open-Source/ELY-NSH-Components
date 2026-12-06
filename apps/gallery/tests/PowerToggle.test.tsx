import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("PowerToggle", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "PowerToggle" } } });
    await app.waitFor("label:Preamp");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./toggles.tsx", opts("PowerToggle"));
    expect(app.shows("role:switch[Power]")).toBe(true);
    await app.keyboard.press("tab");
    await app.keyboard.press("space");
    await app.waitFor("text:power=true");
    await app.press("role:switch[Power]");
    await app.waitFor("text:power=false");
  });
});
