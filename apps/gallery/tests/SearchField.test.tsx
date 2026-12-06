import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("SearchField", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "SearchField" } } });
    await app.waitFor("label:Search");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./inputs.tsx", opts("SearchField"));
    await app.keyboard.press("tab");
    await app.type("label:Search", "kick");
    await app.waitFor("text:search=kick");
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:search=");
    expect(app.shows("role:button[Clear]")).toBe(false);
  });
});
