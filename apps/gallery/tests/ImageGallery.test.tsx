import { describe, open, test } from "nsh/test";

const desk = { platform: "macos" as const, width: 900, height: 900, storage: { demo: "ImageGallery" } };

describe("ImageGallery", () => {
  describe("pointer", () => {
    test("its demo mounts: one named button per picture", async () => {
      const app = await open("./stage.tsx", { storage: { demo: "ImageGallery" } });
      await app.waitFor("role:group[Studio gear]");
      await app.waitFor("role:button[Open Rotary knob]");
      await app.waitFor("role:button[Open Studio monitor]");
    });

    test("a press opens that picture in the lightbox", async () => {
      const app = await open("./stage.tsx", { storage: { demo: "ImageGallery" } });
      await app.press("role:button[Open Studio monitor]");
      await app.waitFor("text:Studio monitor");
    });
  });

  describe("keyboard", () => {
    test("Tab to a picture, Return opens it in the lightbox, Escape closes", async () => {
      const app = await open("./stage.tsx", desk);
      await app.waitFor("role:button[Open Rotary knob]");
      await app.keyboard.press("tab");
      await app.keyboard.press("tab");
      await app.keyboard.press("enter");
      await app.waitFor("text:Vertical fader");
      await app.keyboard.press("escape");
      await app.waitUntil(() => !app.shows("text:Vertical fader"));
    });
  });
});
