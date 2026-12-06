import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("UnitInput", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "UnitInput" } } });
    await app.waitFor("label:Cutoff");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./numbers.tsx", opts("UnitInput"));
    expect(app.shows("text:Hz")).toBe(true);
    await app.keyboard.press("tab");
    await app.keyboard.press("up");
    await app.waitFor("text:freq=450");
  });
});
