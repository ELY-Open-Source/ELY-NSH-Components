import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("PercentInput", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "PercentInput" } } });
    await app.waitFor("label:Mix");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./numbers.tsx", opts("PercentInput"));
    expect(app.shows("text:%")).toBe(true);
    await app.keyboard.press("tab");
    await app.keyboard.press("down");
    await app.waitFor("text:mix=49");
  });
});
