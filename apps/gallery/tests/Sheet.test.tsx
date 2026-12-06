import { describe, open, test } from "nsh/test";

const opts = (only: string, platform: "macos" | "ios" = "macos") => ({ platform, width: 900, height: 900, host: { params: { only } } });

describe("Sheet", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Sheet" } } });
    await app.waitFor("role:button[Export]");
  });

  test("its close button closes it", async () => {
    const app = await open("./overlays.tsx", opts("Sheet"));
    await app.press("role:button[Probe open]");
    await app.waitFor("text:Probe content");
    await app.press("role:button[Close]");
    await app.waitFor("text:got=close");
    await app.waitUntil(() => !app.shows("text:Probe content"));
  });
});
