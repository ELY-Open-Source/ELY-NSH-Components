import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("KpiStrip", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "KpiStrip" } } });
    await app.waitFor("label:/./");
  });

  test("each metric of the strip reads on its own", async () => {
    const app = await open("./reports.tsx", opts("KpiStrip"));
    await app.waitFor("label:Probe kpis");
    await app.waitFor("label:/^Probe a, 12, .*\+1/");
    await app.waitFor("label:Probe b, 48 kHz");
  });

  test("two metrics with one name stay two", async () => {
    const app = await open("./reports.tsx", opts("KpiStrip"));
    await app.waitFor("label:Probe b, 48 kHz");
    await app.waitFor("label:Probe b, 96 kHz");
  });
});
