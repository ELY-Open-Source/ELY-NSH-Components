import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("Switch", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Switch" } } });
    await app.waitFor("label:Phantom power");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./toggles.tsx", opts("Switch"));
    expect(app.shows("role:switch[Sync]")).toBe(true);
    await app.keyboard.press("tab");
    await app.keyboard.press("space");
    await app.waitFor("text:sync=true");
    await app.press("role:switch[Sync]");
    await app.waitFor("text:sync=false");
  });
});
