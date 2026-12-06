import { describe, open, test } from "nsh/test";

const opts = { platform: "macos" as const, width: 900, height: 900, storage: { only: "AttachmentBar" } };

describe("AttachmentBar", () => {
  describe("pointer", () => {
    test("its demo mounts: three chips", async () => {
      const app = await open("./stage.tsx", { storage: { demo: "AttachmentBar" } });
      await app.waitFor("label:Remove session-sheet.pdf");
    });

    test("each chip removes its own file", async () => {
      const app = await open("./files.tsx", opts);
      await app.press("label:Remove snare.wav");
      await app.waitFor("text:got=remove:1");
    });
  });

  describe("keyboard", () => {
    test("the bar is one stop: Right moves to the next chip, Delete removes it", async () => {
      const app = await open("./files.tsx", opts);
      await app.waitFor("label:Remove kick.wav");
      await app.keyboard.press("tab");
      await app.keyboard.press("right");
      await app.keyboard.press("delete");
      await app.waitFor("text:got=remove:1");
    });
  });
});
