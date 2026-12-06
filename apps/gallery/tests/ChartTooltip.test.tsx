import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("ChartTooltip", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "ChartTooltip" } } });
    await app.waitFor("label:Chart readout");
  });

  test("it lists each series with its value", async () => {
    const app = await open("./charts.tsx", opts("ChartTooltip"));
    await app.waitFor("text:Probe drums");
    await app.waitFor("text:2.5");
  });
});
