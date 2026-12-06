import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("ProgressRing", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "ProgressRing" } } });
    await app.waitFor("role:progressbar[Rendering]");
  });

  test("a progress named for screen readers", async () => {
    const app = await open("./feedback.tsx", opts("ProgressRing"));
    await app.waitFor("role:progressbar[Probe ring]");
  });
});
