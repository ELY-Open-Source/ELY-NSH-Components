import { describe, open, test } from "nsh/test";

describe("SafeArea", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "SafeArea" } } });
    await app.waitFor("text:Mixer");
  });

  test("keeps its content inside the safe-area insets", async () => {
    const app = await open("./layout.tsx", { platform: "ios", width: 375, height: 815, safeArea: { top: 47, bottom: 34 }, host: { params: { only: "SafeArea" } } });
    await app.waitFor("text:inset=0,47,375x17");
  });
});
