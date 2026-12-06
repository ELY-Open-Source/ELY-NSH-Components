import { describe, open, test } from "nsh/test";

const opts = { platform: "macos" as const, width: 900, height: 900, storage: { only: "ImageCropper" } };

describe("ImageCropper", () => {
  describe("pointer", () => {
    test("its demo mounts: the picture, the aspect choice and Reset", async () => {
      const app = await open("./stage.tsx", { storage: { demo: "ImageCropper" } });
      await app.waitFor("role:image[Cover art]");
      await app.waitFor("label:Crop area");
      await app.waitFor("role:button[Reset]");
    });

    test("1:1 centres a square; dragging its body moves it right at the same size", async () => {
      const app = await open("./players.tsx", opts);
      await app.waitFor("text:crop=none");
      await app.press("text:1:1");
      await app.waitFor("text:crop=17,0,67,100");
      await app.drag("role:image[Probe] >> nth=0", { x: 60, y: 0 });
      await app.waitFor("text:/^crop=(1[89]|2[0-9]|3[0-3]),0,67,100$/");
    });
  });

  describe("keyboard", () => {
    test("Shift with arrows shrinks, arrows move, Reset restores", async () => {
      const app = await open("./players.tsx", opts);
      await app.waitFor("role:image[Probe]");
      await app.waitFor("text:crop=none");
      await app.keyboard.press("tab");
      await app.keyboard.press("shift+left");
      await app.waitFor("text:/^crop=0,0,99,100$/");
      await app.keyboard.press("right");
      await app.waitFor("text:/^crop=1,0,99,100$/");
      await app.press("role:button[Reset]");
      await app.waitFor("text:/^crop=0,0,100,100$/");
    });
  });
});
