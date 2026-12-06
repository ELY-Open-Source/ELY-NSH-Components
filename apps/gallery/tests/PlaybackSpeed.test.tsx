import { describe, expect, open, test } from "nsh/test";

const opts = { platform: "macos" as const, width: 900, height: 900, storage: { only: "PlaybackSpeed" } };

describe("PlaybackSpeed", () => {
  describe("pointer", () => {
    test("its demo mounts: the rates read as multiples", async () => {
      const app = await open("./stage.tsx", { storage: { demo: "PlaybackSpeed" } });
      await app.waitFor("label:1.25x");
      await app.waitFor("label:2x");
    });

    test("a press chooses a rate", async () => {
      const app = await open("./controls.tsx", opts);
      await app.press("label:1.5x");
      await app.waitFor("text:rate=1.5");
      await app.press("label:0.5x");
      await app.waitFor("text:rate=0.5");
    });
  });

  describe("keyboard", () => {
    test("Tab reaches the chosen rate, the arrows move between them, Space picks", async () => {
      const app = await open("./controls.tsx", opts);
      await app.waitFor("label:1x");
      await app.keyboard.press("tab");
      await app.keyboard.press("right");
      await app.keyboard.press("space");
      await app.waitFor("text:rate=1.25");
      await app.keyboard.press("left");
      await app.keyboard.press("left");
      await app.keyboard.press("space");
      await app.waitFor("text:rate=0.5");
    });
  });
});
