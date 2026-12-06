import { describe, expect, open, test } from "nsh/test";

const opts = { platform: "macos" as const, width: 900, height: 900, storage: { only: "CameraCapture" } };
const pixel = new Uint8Array([137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0, 0, 0, 31, 21, 196, 137, 0, 0, 0, 10, 73, 68, 65, 84, 120, 156, 99, 0, 1, 0, 0, 5, 0, 1, 13, 10, 45, 180, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130]);

describe("CameraCapture", () => {
  describe("pointer", () => {
    test("its demo mounts: the viewfinder says there is no feed", async () => {
      const app = await open("./stage.tsx", { storage: { demo: "CameraCapture" } });
      await app.waitFor("label:/^Studio camera/");
      await app.waitFor("text:No camera feed");
    });

    test("switch and shutter report; the photo offers Retake, and Use waits for it to load", async () => {
      const app = await open("./controls.tsx", opts);
      app.onPick(() => [{ name: "shot.png", type: "image/png", data: pixel }]);
      await app.press("label:Switch camera");
      await app.waitFor("text:camera=switch");
      await app.press("label:Take photo");
      await app.waitFor("text:camera=capture");
      await app.waitFor("label:Use photo");
      // Headless NSH decodes no image, so the photo never reports loaded and Use stays off (the decode itself is §8).
      await app.press("label:Use photo").catch(() => {});
      await app.waitFor("text:camera=capture");
      await app.press("label:Retake");
      await app.waitFor("text:camera=retake");
      await app.waitFor("label:Take photo");
    });
  });

  describe("keyboard", () => {
    test("Return on the shutter takes a photo", async () => {
      const app = await open("./controls.tsx", opts);
      app.onPick(() => [{ name: "shot.png", type: "image/png", data: pixel }]);
      await app.waitFor("label:Take photo");
      await app.keyboard.press("tab");
      await app.keyboard.press("tab");
      await app.keyboard.press("enter");
      await app.waitFor("text:camera=capture");
    });
  });
});
