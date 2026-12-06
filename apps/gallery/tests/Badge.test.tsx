import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("Badge", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Badge" } } });
    await app.waitFor("text:NEW");
  });

  test("reads as its word", async () => {
    const app = await open("./feedback.tsx", opts("Badge"));
    await app.waitFor("text:PROBE");
  });
});
