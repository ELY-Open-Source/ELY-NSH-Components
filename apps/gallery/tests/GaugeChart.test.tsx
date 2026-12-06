import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("GaugeChart", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "GaugeChart" } } });
    await app.waitFor("label:Master level");
  });

  test("the dial reads its value of its end", async () => {
    const app = await open("./charts.tsx", opts("GaugeChart"));
    await app.waitFor("label:Probe gauge");
    await app.waitFor("text:25");
  });

  test("a value outside the dial shows why", async () => {
    const app = await open("./charts.tsx", opts("GaugeBad"));
    await app.waitFor("text:Value 120 is outside 0 to 100");
  });
});
