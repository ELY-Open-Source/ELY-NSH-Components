import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("AreaChart", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "AreaChart" } } });
    await app.waitFor("label:Listening hours");
  });

  test("the keys step through it and the readout names what is in hand", async () => {
    const app = await open("./charts.tsx", opts("AreaChart"));
    await app.waitFor("label:Probe area");
    await app.keyboard.press("Tab");
    await app.keyboard.press("ArrowRight");
    await app.waitFor("text:/Probe a: Probe s: 3/");
    await app.keyboard.press("ArrowRight");
    await app.waitFor("text:/Probe b: Probe s: 1,820/");
  });
});
