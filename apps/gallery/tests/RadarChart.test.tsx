import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("RadarChart", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "RadarChart" } } });
    await app.waitFor("label:Mix balance");
  });

  test("the keys step through it and the readout names what is in hand", async () => {
    const app = await open("./charts.tsx", opts("RadarChart"));
    await app.waitFor("label:Probe radar");
    await app.keyboard.press("Tab");
    await app.keyboard.press("ArrowRight");
    await app.waitFor("text:/Probe sub: Probe mix: 7/");
    await app.keyboard.press("ArrowRight");
    await app.waitFor("text:/Probe mid: Probe mix: 5/");
  });

  test("each axis is named around it", async () => {
    const app = await open("./charts.tsx", opts("RadarChart"));
    await app.waitFor("text:/Probe air/i");
  });
});
