import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("SplitButton", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "SplitButton" } } });
    await app.waitFor("role:button[Export]");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./buttons.tsx", opts("SplitButton"));
    await app.press("role:button[Export]");
    await app.waitFor("text:split=1");
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:split=2");
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:SVG");
    // The open menu's items are Tab stops here: PNG, then SVG.
    await app.keyboard.press("tab");
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:format=SVG");
  });
});
