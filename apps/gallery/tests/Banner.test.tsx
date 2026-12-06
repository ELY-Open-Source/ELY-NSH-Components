import { describe, open, test } from "nsh/test";

const opts = (only: string, platform: "macos" | "ios" = "macos") => ({ platform, width: 900, height: 900, storage: { only } });

describe("Banner", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { storage: { demo: "Banner" } });
    await app.waitFor("text:Offline. Changes sync when the connection returns.");
  });

  test("its action reports", async () => {
    const app = await open("./overlays.tsx", opts("Banner"));
    await app.press("role:button[Probe retry]");
    await app.waitFor("text:got=action");
  });
});
