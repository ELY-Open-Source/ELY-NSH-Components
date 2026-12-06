import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("BoxPlot", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "BoxPlot" } } });
    await app.waitFor("label:Loudness per instrument");
  });

  test("the keys reach a box and the readout gives its five numbers and outliers", async () => {
    const app = await open("./charts.tsx", opts("BoxPlot"));
    await app.waitFor("label:Probe box");
    await app.keyboard.press("Tab");
    await app.keyboard.press("ArrowRight");
    await app.waitFor("text:/Probe g: 1 to 8, median 5, Q1 3, Q3 7. Probe g outlier: 100/");
  });

  test("a group with no values shows why instead of a chart", async () => {
    const app = await open("./charts.tsx", opts("BoxBad"));
    await app.waitFor("text:Values that are not numbers: 1");
  });
});
