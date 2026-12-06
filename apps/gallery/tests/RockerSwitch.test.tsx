import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("RockerSwitch", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "RockerSwitch" } } });
    await app.waitFor("label:Mic input");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./toggles.tsx", opts("RockerSwitch"));
    expect(app.shows("role:switch[Rocker]")).toBe(true);
    await app.keyboard.press("tab");
    await app.keyboard.press("space");
    await app.waitFor("text:rocker=true");
    await app.press("role:switch[Rocker]");
    await app.waitFor("text:rocker=false");
  });
});
