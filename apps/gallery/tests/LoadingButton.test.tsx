import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } }, clock: {} });

describe("LoadingButton", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "LoadingButton" } }, clock: {} });
    await app.waitFor("role:button[Sync]");
    await app.waitFor("role:button[/^Upload, /]");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./buttons.tsx", opts("LoadingButton"));
    expect(app.shows("role:button[/^Upload, /]")).toBe(true);
    await app.press("role:button[/^Upload, /]");
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.wait(100);
    expect(app.shows("text:loading=0")).toBe(true);
  });
});
