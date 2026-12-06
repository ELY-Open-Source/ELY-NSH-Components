import { describe, expect, open, test } from "nsh/test";

const opts = { platform: "macos" as const, width: 900, height: 900, storage: { only: "MediaControls" } };

describe("MediaControls", () => {
  describe("pointer", () => {
    test("its demo mounts: a named bar with play and full screen", async () => {
      const app = await open("./stage.tsx", { storage: { demo: "MediaControls" } });
      await app.waitFor("role:group[Night drive]");
      await app.waitFor("label:Enter full screen");
    });

    test("play and full screen report and flip their names", async () => {
      const app = await open("./controls.tsx", opts);
      await app.press("label:Play");
      await app.waitFor("text:playing=true full=false");
      await app.press("label:Enter full screen");
      await app.waitFor("text:playing=true full=true");
      await app.waitFor("label:Exit full screen");
    });
  });

  describe("keyboard", () => {
    test("Return on play toggles it", async () => {
      const app = await open("./controls.tsx", opts);
      await app.keyboard.press("tab");
      await app.keyboard.press("enter");
      await app.waitFor("text:playing=true full=false");
      await app.waitFor("label:Pause");
    });

    test("the desktop volume rail reports its level", async () => {
      const app = await open("./controls.tsx", opts);
      await app.waitFor("text:volume=0.5");
      for (let i = 0; i < 4; i++) await app.keyboard.press("tab");
      await app.keyboard.press("end");
      await app.waitFor("text:volume=1");
    });
  });
});
