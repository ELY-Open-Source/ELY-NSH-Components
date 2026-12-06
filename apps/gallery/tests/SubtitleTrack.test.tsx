import { describe, expect, open, test } from "nsh/test";

const opts = { platform: "macos" as const, width: 900, height: 900, storage: { only: "SubtitleTrack" } };

describe("SubtitleTrack", () => {
  describe("pointer", () => {
    test("its demo mounts: Off first, then each track", async () => {
      const app = await open("./stage.tsx", { storage: { demo: "SubtitleTrack" } });
      await app.waitFor("role:radio[Off]");
      await app.waitFor("role:radio[German]");
    });

    test("a press picks Off or a track", async () => {
      const app = await open("./controls.tsx", opts);
      await app.press("role:radio[Spanish]");
      await app.waitFor("text:track=Spanish");
      await app.press("role:radio[Off]");
      await app.waitFor("text:track=off");
    });

    test("a blank or Off-named track is left out: one Off radio, no unnamed radio", async () => {
      const app = await open("./controls.tsx", { ...opts, storage: { only: "SubtitleBlank" } });
      await app.waitFor("role:radio[English]");
      expect(app.shows("role:radio[Off] >> nth=1")).toBe(false);
      expect(app.shows("role:radio[]")).toBe(false);
    });
  });

  describe("keyboard", () => {
    test("the arrows move between Off and the tracks", async () => {
      const app = await open("./controls.tsx", opts);
      await app.keyboard.press("tab");
      await app.keyboard.press("down");
      await app.waitFor("text:track=English");
    });
  });
});
