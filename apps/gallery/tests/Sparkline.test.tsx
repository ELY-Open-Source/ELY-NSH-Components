import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, storage: { only } });

describe("Sparkline", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { storage: { demo: "Sparkline" } });
    await app.waitFor("label:Master level trend");
  });

  test("its probe mounts with its name", async () => {
    const app = await open("./charts.tsx", opts("Sparkline"));
    await app.waitFor("label:Probe spark");
  });
});
