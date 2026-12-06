import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("Alert", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Alert" } } });
    await app.waitFor("role:group[Clipping detected, Channel 3 peaked above 0 dB during the bounce.]");
  });

  test("role, label and keyboard: its dismiss", async () => {
    const app = await open("./feedback.tsx", opts("Alert"));
    await app.waitFor("role:group[Probe alert, Probe detail]");
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:dismissed=1");
  });
});
