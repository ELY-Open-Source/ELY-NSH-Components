import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("ProgressBar", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "ProgressBar" } } });
    await app.waitFor("role:progressbar[Exporting]");
  });

  test("a progress named for screen readers", async () => {
    const app = await open("./feedback.tsx", opts("ProgressBar"));
    await app.waitFor("role:progressbar[Probe bar]");
  });

  test("a value that is not a number shows no percent", async () => {
    const app = await open("./feedback.tsx", opts("ProgressNaN"));
    await app.waitFor("role:progressbar[Probe nan]");
    if (app.texts().some((t) => t.endsWith("%"))) throw new Error("NaN read as a percent");
  });
});
