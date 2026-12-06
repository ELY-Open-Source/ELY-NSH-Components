import { describe, open, test } from "nsh/test";

const opts = (only: string, platform: "macos" | "ios" = "macos") => ({ platform, width: 900, height: 900, host: { params: { only } } });

describe("Popover", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Popover" } } });
    await app.waitFor("role:button[Input source]");
  });

  test("a press opens it and Escape closes it", async () => {
    const app = await open("./overlays.tsx", opts("Popover"));
    await app.press("role:button[Probe trigger]");
    await app.waitFor("text:Probe body");
    await app.waitFor("text:got=open true");
    await app.keyboard.press("escape");
    await app.waitFor("text:got=open false");
  });
});
