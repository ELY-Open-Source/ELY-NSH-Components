import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 800, storage: { only } });

describe("SafeArea", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { storage: { demo: "SafeArea" } });
    await app.waitFor("text:Mixer");
  });

  test("keeps its content inside the safe-area insets", async () => {
    const app = await open("./layout.tsx", { platform: "ios", width: 375, height: 815, safeArea: { top: 47, bottom: 34 }, storage: { only: "SafeArea" } });
    await app.waitFor("text:inset=0,47,375x17");
  });
});
