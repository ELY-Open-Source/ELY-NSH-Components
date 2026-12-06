import { describe, expect, open, test } from "nsh/test";

const opts = { platform: "macos" as const, width: 900, height: 900, storage: { only: "Scrubber" } };

describe("Scrubber", () => {
  describe("pointer", () => {
    test("its demo mounts: the rail and its time", async () => {
      const app = await open("./stage.tsx", { storage: { demo: "Scrubber" } });
      await app.waitFor("label:Track position");
      await app.waitFor("text:1:14 / 3:32");
    });

    test("a drag past either end seeks to that end", async () => {
      const app = await open("./controls.tsx", opts);
      await app.waitFor("label:Probe");
      await app.drag("label:Probe", { x: 1000, y: 0 });
      await app.waitFor("text:at=120");
      await app.drag("label:Probe", { x: -1000, y: 0 });
      await app.waitFor("text:at=0");
    });
  });

  describe("keyboard", () => {
    test("Home and End seek to the ends", async () => {
      const app = await open("./controls.tsx", opts);
      await app.keyboard.press("tab");
      await app.keyboard.press("end");
      await app.waitFor("text:at=120");
      await app.keyboard.press("home");
      await app.waitFor("text:at=0");
    });
  });
});
