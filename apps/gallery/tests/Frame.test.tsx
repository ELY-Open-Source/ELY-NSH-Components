import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 800, host: { params: { only } } });

describe("Frame", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Frame" } } });
    await app.waitFor("text:MONITOR");
  });

  test("its label set into the outline names the region", async () => {
    const app = await open("./layout.tsx", opts("Frame"));
    await app.waitFor("text:PROBE FRAME");
    await app.waitFor("label:Probe frame");
  });
});
