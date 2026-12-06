import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } }, clock: {} });

describe("InlineEdit", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "InlineEdit" } }, clock: {} });
    await app.waitFor("role:button[/^Track title, /]");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./inputs.tsx", opts("InlineEdit"));
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.type("label:Title", " (alt)");
    await app.keyboard.press("escape");
    await app.waitFor("role:button[Title, Take 1]");
    expect(app.shows("text:title=Take 1")).toBe(true);
    await app.press("role:button[Title, Take 1]");
    await app.type("label:Title", "\n");
    await app.wait(100);
    expect(app.shows("text:title=Take 1")).toBe(true);
    await app.press("role:button[Title, Take 1]");
    await app.type("label:Title", "2\n");
    await app.waitFor("text:title=Take 12");
  });
});
