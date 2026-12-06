import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("TransferList", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "TransferList" } } });
    await app.waitFor("label:Channels");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./selects.tsx", opts("TransferList"));
    await app.keyboard.press("tab");
    await app.keyboard.press("space");
    await app.press("role:button[Add to chosen]");
    await app.waitFor("text:chans=Kick,Bass");
    await app.press("role:button[Bass]");
    await app.press("role:button[Remove from chosen]");
    await app.waitFor("text:chans=Kick");
  });
});
