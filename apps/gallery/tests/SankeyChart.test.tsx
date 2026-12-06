import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("SankeyChart", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "SankeyChart" } } });
    await app.waitFor("label:Signal routing");
  });

  test("the keys reach a node and the readout gives the flows through it", async () => {
    const app = await open("./charts.tsx", opts("SankeyChart"));
    await app.waitFor("label:Probe flows");
    await app.keyboard.press("Tab");
    await app.keyboard.press("ArrowRight");
    await app.waitFor("text:/Probe in to Probe bus: 3/");
  });

  test("flows that loop show why", async () => {
    const app = await open("./charts.tsx", opts("SankeyLoop"));
    await app.waitFor("text:Flows form a loop");
  });
});
