import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("CloseButton", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "CloseButton" } } });
    await app.waitFor("role:button[Close panel]");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./buttons.tsx", opts("CloseButton"));
    await app.press("role:button[Close]");
    await app.waitFor("text:close=1");
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:close=2");
  });
});
