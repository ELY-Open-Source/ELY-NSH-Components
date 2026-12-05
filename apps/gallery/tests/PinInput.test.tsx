import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, storage: { only } });

describe("PinInput", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { storage: { demo: "PinInput" } });
    await app.waitFor("label:PIN");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./inputs.tsx", opts("PinInput"));
    await app.keyboard.press("tab");
    await app.type("label:PIN", "2580");
    await app.waitFor("text:pin=2580");
    await app.waitFor("text:done=2580");
    expect(app.shows("text:2")).toBe(false);
  });
});
