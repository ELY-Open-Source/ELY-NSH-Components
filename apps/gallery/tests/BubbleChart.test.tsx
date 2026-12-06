import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("BubbleChart", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "BubbleChart" } } });
    await app.waitFor("label:Tracks by tempo, length");
  });

  test("the keys step through it and the readout names what is in hand", async () => {
    const app = await open("./charts.tsx", opts("BubbleChart"));
    await app.waitFor("label:Probe bubbles");
    await app.keyboard.press("Tab");
    await app.keyboard.press("ArrowRight");
    await app.waitFor("text:/x 120, y 4, 240/");
    await app.keyboard.press("ArrowRight");
    await app.waitFor("text:/x 90, y 3, 60/");
  });
});
