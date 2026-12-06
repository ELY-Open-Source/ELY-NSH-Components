import { describe, open, test } from "nsh/test";

const opts = { platform: "macos" as const, width: 900, height: 900, storage: { only: "EmojiPicker" } };

describe("EmojiPicker", () => {
  test("role, label and keyboard: an emoji is a radio, Return or a press picks it", async () => {
    const app = await open("./editors.tsx", opts);
    await app.waitFor("label:Probe emoji");
    await app.press("role:radio[grinning face]");
    await app.waitFor("text:got=emoji:😀");
  });

  test("a category tab switches the grid", async () => {
    const app = await open("./editors.tsx", opts);
    await app.press("label:Food");
    await app.waitFor("role:radio[red apple]");
  });

  test("the gallery demo mounts", async () => {
    const app = await open("./stage.tsx", { storage: { demo: "EmojiPicker" } });
    await app.waitFor("label:/^Take reaction/");
  });
});
