import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("EmptyState", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "EmptyState" } } });
    await app.waitFor("text:No takes yet");
  });

  test("role, label and keyboard: its one action", async () => {
    const app = await open("./feedback.tsx", opts("EmptyState"));
    await app.waitFor("text:Probe empty");
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:action=1");
  });
});
