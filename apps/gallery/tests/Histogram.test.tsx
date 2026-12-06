import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("Histogram", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Histogram" } } });
    await app.waitFor("label:Take lengths");
  });

  test("the keys step through the bins and the readout counts each", async () => {
    const app = await open("./charts.tsx", opts("Histogram"));
    await app.waitFor("label:Probe bins");
    await app.keyboard.press("Tab");
    await app.keyboard.press("ArrowRight");
    await app.waitFor("text:0 to 2: 2");
  });

  test("a value that is not a number shows why", async () => {
    const app = await open("./charts.tsx", opts("HistBad"));
    await app.waitFor("text:Values that are not numbers: 1");
  });
});
