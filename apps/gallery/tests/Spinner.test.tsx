import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("Spinner", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Spinner" } } });
    await app.waitFor("role:progressbar[Bouncing]");
  });

  test("a busy progress named for screen readers", async () => {
    const app = await open("./feedback.tsx", opts("Spinner"));
    await app.waitFor("role:progressbar[Probe spin]");
  });
});
