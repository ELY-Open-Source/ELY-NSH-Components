import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 800, host: { params: { only } } });

describe("Panel", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Panel" } } });
    await app.waitFor("text:MASTER");
  });

  test("an uppercase label naming the region", async () => {
    const app = await open("./layout.tsx", opts("Panel"));
    await app.waitFor("text:PROBE PANEL");
    await app.waitFor("label:Probe panel");
  });
});
