import { describe, open, test } from "nsh/test";

const opts = { platform: "macos" as const, width: 900, height: 1400, storage: { only: "WhiteboardCanvas" } };

describe("WhiteboardCanvas", () => {
  test("a drag draws a stroke, Undo takes it back", async () => {
    const app = await open("./editing.tsx", opts);
    await app.drag("role:image[Probe board]", { x: 160, y: 40 });
    await app.waitFor("text:got=strokes:1");
    await app.drag("role:image[Probe board]", { x: -80, y: 60 });
    await app.waitFor("text:got=strokes:2");
    await app.press("role:button[Undo]");
    await app.waitFor("text:got=strokes:1");
  });

  test("role, label and keyboard: Tab reaches the board, Delete clears it", async () => {
    const app = await open("./editing.tsx", opts);
    await app.drag("role:image[Probe board]", { x: 120, y: 20 });
    await app.waitFor("text:got=strokes:1");
    await app.keyboard.press("tab");
    await app.keyboard.press("delete");
    await app.waitFor("text:got=strokes:0");
  });

  test("without a label it is called Drawing area", async () => {
    const app = await open("./editing.tsx", { ...opts, storage: { only: "WhiteboardDefault" } });
    await app.waitFor("role:image[Drawing area]");
  });

  test("the gallery demo mounts", async () => {
    const app = await open("./stage.tsx", { storage: { demo: "WhiteboardCanvas" } });
    await app.waitFor("role:image[Whiteboard]");
  });
});
