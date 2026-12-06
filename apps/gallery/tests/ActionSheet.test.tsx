import { describe, open, test } from "nsh/test";

const opts = (only: string, platform: "macos" | "ios" = "macos") => ({ platform, width: 900, height: 900, host: { params: { only } } });

describe("ActionSheet", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "ActionSheet" } } });
    await app.waitFor("role:button[Take options]");
  });

  test("an action is chosen by its place", async () => {
    const app = await open("./overlays.tsx", opts("ActionSheet"));
    await app.press("role:button[Probe open]");
    await app.press("role:button[Probe rename]");
    await app.waitFor("text:got=choose 1");
  });

  test("a list taller than a small phone scrolls to its last action", async () => {
    const app = await open("./overlays.tsx", { platform: "ios", width: 320, height: 650, host: { params: { only: "ActionSheetLong" } } });
    await app.press("role:button[Probe open]");
    await app.waitFor("role:button[Close]");
    await app.scroll("role:button[Probe act 0]", 600);
    await app.press("role:button[Probe act 13]");
    await app.waitFor("text:got=choose 13");
  });
});
