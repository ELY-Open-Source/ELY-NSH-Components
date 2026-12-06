import { describe, expect, open, test } from "nsh/test";

const opts = { platform: "macos" as const, width: 900, height: 900, storage: { only: "VolumeControl" } };

describe("VolumeControl", () => {
  describe("pointer", () => {
    test("its demo mounts: a named level rail", async () => {
      const app = await open("./stage.tsx", { storage: { demo: "VolumeControl" } });
      await app.waitFor("label:Monitor volume");
    });

    test("mute drops to zero and comes back", async () => {
      const app = await open("./controls.tsx", opts);
      await app.press("label:Mute");
      await app.waitFor("text:level=0");
      await app.press("label:Unmute");
      await app.waitFor("text:level=0.7");
    });

    test("unmuting after the maximum shrinks restores at most the new maximum", async () => {
      const app = await open("./controls.tsx", { ...opts, storage: { only: "VolumeMax" } });
      await app.waitFor("text:level=0.7");
      await app.press("label:/Mute|Unmute|Probe/");
      await app.waitFor("text:level=0");
      await app.press("label:Shrink");
      await app.press("label:/Mute|Unmute|Probe/");
      await app.waitFor("text:level=0.5");
    });
  });

  describe("keyboard", () => {
    test("End on the rail reaches the top", async () => {
      const app = await open("./controls.tsx", opts);
      await app.waitFor("text:level=0.7");
      await app.keyboard.press("tab");
      await app.keyboard.press("tab");
      await app.keyboard.press("end");
      await app.waitFor("text:level=1");
    });
  });
});
