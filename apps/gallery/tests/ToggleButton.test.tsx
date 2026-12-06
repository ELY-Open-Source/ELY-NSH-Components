import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("ToggleButton", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "ToggleButton" } } });
    await app.waitFor("role:button[Loop]");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./buttons.tsx", opts("ToggleButton"));
    await app.press("label:Loop");
    await app.waitFor("text:toggle=true");
    await app.keyboard.press("tab");
    await app.keyboard.press("space");
    await app.waitFor("text:toggle=false");
    await app.keyboard.press("enter");
    await app.waitFor("text:toggle=true");
  });
});
