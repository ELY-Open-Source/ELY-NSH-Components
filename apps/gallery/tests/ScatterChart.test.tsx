import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("ScatterChart", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "ScatterChart" } } });
    await app.waitFor("label:Tempo vs loudness");
  });

  test("the keys step through it and the readout names what is in hand", async () => {
    const app = await open("./charts.tsx", opts("ScatterChart"));
    await app.waitFor("label:Probe scatter");
    await app.keyboard.press("Tab");
    await app.keyboard.press("ArrowRight");
    await app.waitFor("text:/x 120, y −8.5/");
    await app.keyboard.press("ArrowRight");
    await app.waitFor("text:/x 90, y −6/");
  });

  test("its axes are named", async () => {
    const app = await open("./charts.tsx", opts("ScatterChart"));
    await app.waitFor("text:/Probe tempo/i");
    await app.waitFor("text:/Probe loud/i");
  });

  test("a point that is not a number shows why instead of a chart", async () => {
    const app = await open("./charts.tsx", opts("ScatterBad"));
    await app.waitFor("text:Values that are not numbers: 1");
  });
});
