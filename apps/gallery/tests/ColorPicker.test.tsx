import { describe, open, test } from "nsh/test";

const opts = { platform: "macos" as const, width: 900, height: 900, storage: { only: "ColorPicker" } };

describe("ColorPicker", () => {
  test("role, label and keyboard: the hue slider moves with arrows and reports a hex color", async () => {
    const app = await open("./editors.tsx", opts);
    await app.waitFor("label:Probe color");
    await app.keyboard.press("tab");
    await app.keyboard.press("tab");
    await app.keyboard.press("right");
    await app.waitFor("text:/got=color:#[0-9a-f]{6}$/");
  });

  test("typing a hex value sets the color", async () => {
    const app = await open("./editors.tsx", opts);
    await app.clear("label:/Probe color, Hex/");
    await app.type("label:/Probe color, Hex/", "#ff0000");
    await app.keyboard.press("enter");
    await app.waitFor("text:got=color:#ff0000");
  });

  test("the gallery demo mounts", async () => {
    const app = await open("./stage.tsx", { storage: { demo: "ColorPicker" } });
    await app.waitFor("label:/^Track color/");
  });
});
