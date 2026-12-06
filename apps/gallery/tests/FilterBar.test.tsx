import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("FilterBar", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "FilterBar" } } });
    await app.waitFor("role:button[Clear]");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./forms.tsx", opts("FilterBar"));
    expect(app.shows("role:button[Clear]")).toBe(false);
    await app.keyboard.press("tab");
    await app.keyboard.press("space");
    await app.waitFor("text:filter=A");
    await app.press("role:button[Clear]");
    await app.waitFor("text:filter=");
  });
});
