import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("CopyButton", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "CopyButton" } } });
    await app.waitFor("role:button[Copy color]");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./buttons.tsx", opts("CopyButton"));
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:copied=#1F6FEB");
    expect(app.clipboard()).toBe("#1F6FEB");
  });
});
