import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("StatusDot", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "StatusDot" } } });
    await app.waitFor("text:SYNC LINK");
  });

  test("names its status for screen readers", async () => {
    const app = await open("./feedback.tsx", opts("StatusDot"));
    await app.waitFor("text:PROBE LINK");
  });
});
