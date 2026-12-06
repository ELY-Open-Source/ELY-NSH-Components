import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("FunnelChart", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "FunnelChart" } } });
    await app.waitFor("label:Sessions to release");
  });

  test("each step reads its value and its share of the first", async () => {
    const app = await open("./charts.tsx", opts("FunnelChart"));
    await app.waitFor("label:/^Probe end: 50, 25/");
  });
});
