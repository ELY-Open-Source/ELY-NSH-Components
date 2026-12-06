import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("Checkbox", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Checkbox" } } });
    await app.waitFor("label:Normalize on export");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./toggles.tsx", opts("Checkbox"));
    expect(app.shows("role:checkbox[Loop]")).toBe(true);
    await app.keyboard.press("tab");
    await app.keyboard.press("space");
    await app.waitFor("text:loop=true");
    await app.press("role:checkbox[Loop]");
    await app.waitFor("text:loop=false");
  });
});
