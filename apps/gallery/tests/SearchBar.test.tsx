import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("SearchBar", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "SearchBar" } } });
    await app.waitFor("role:button[Search]");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./forms.tsx", opts("SearchBar"));
    await app.waitFor("role:search[Probe search]");
    await app.press("role:button[Search]");
    expect(app.shows("text:search=")).toBe(true);
    await app.type("label:Probe search", "kick");
    await app.keyboard.press("enter");
    await app.waitFor("text:search=kick");
  });
});
