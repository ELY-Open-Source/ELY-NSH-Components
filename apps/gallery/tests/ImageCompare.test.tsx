import { describe, expect, open, test } from "nsh/test";

const opts = { platform: "macos" as const, width: 900, height: 900, storage: { only: "ImageCompare" } };

describe("ImageCompare", () => {
  describe("pointer", () => {
    test("its demo mounts: the divider is named and reads both sides", async () => {
      const app = await open("./stage.tsx", { storage: { demo: "ImageCompare" } });
      await app.waitFor("label:Waveform edit");
    });

    test("a 120pt drag left on the 432pt frame lands near 22; past the edge, at 0", async () => {
      const app = await open("./controls.tsx", opts);
      await app.waitFor("label:Probe");
      await app.drag("label:Probe", { x: -120, y: 0 });
      await app.waitFor("text:/^compare=(2[0-4])$/");
      await app.drag("label:Probe", { x: -1000, y: 0 });
      await app.waitFor("text:compare=0");
    });
  });

  describe("keyboard", () => {
    test("the arrows move the divider and report it", async () => {
      const app = await open("./controls.tsx", opts);
      await app.waitFor("label:Probe");
      await app.keyboard.press("tab");
      await app.keyboard.press("right");
      await app.waitFor("text:/^compare=5[1-9]$/");
      await app.keyboard.press("home");
      await app.waitFor("text:compare=0");
    });
  });
});
