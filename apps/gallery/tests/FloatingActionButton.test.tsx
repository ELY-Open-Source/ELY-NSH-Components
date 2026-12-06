import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("FloatingActionButton", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "FloatingActionButton" } } });
    await app.waitFor("role:button[New track]");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./buttons.tsx", opts("FloatingActionButton"));
    await app.press("role:button[New track]");
    await app.waitFor("text:fab=1");
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:fab=2");
  });
});
