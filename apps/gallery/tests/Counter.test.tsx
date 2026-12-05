import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, storage: { only } });

describe("Counter", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { storage: { demo: "Counter" } });
    await app.waitFor("text:TAKES");
  });

  test("screen readers hear the name and the count", async () => {
    const app = await open("./feedback.tsx", opts("Counter"));
    await app.waitFor("label:Probe count, 3");
  });
});
