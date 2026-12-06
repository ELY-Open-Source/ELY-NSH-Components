import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("IconButton", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "IconButton" } } });
    await app.waitFor("role:button[Add]");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./buttons.tsx", opts("IconButton"));
    // A glyph with no label is named by its action.
    expect(app.shows("role:button[Play]")).toBe(true);
    await app.press("role:button[Add]");
    await app.waitFor("text:icon=1");
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:icon=2");
    await app.keyboard.press("tab");
    await app.keyboard.press("space");
    await app.waitFor("text:icon=3");
  });
});
