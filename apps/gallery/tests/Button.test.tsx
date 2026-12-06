import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("Button", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Button" } } });
    await app.waitFor("role:button[Save]");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./buttons.tsx", opts("Button"));
    await app.press("role:button[Save]");
    await app.waitFor("text:button=1");
    expect(app.enabled("role:button[Details]")).toBe(false);
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:button=2");
    await app.keyboard.press("space");
    await app.waitFor("text:button=3");
  });
});
