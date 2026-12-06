import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("Tag", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Tag" } } });
    await app.waitFor("text:Drums");
  });

  test("role, label and keyboard: its remove button", async () => {
    const app = await open("./feedback.tsx", opts("Tag"));
    await app.waitFor("role:button[Remove Probe]");
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:removed=1");
  });
});
