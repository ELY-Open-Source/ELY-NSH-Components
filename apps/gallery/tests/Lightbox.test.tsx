import { describe, open, test } from "nsh/test";

const opts = { platform: "macos" as const, width: 900, height: 900, host: { params: { only: "Lightbox" } } };

describe("Lightbox", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Lightbox" } } });
    await app.waitFor("role:button[Prints]");
  });

  test("the arrows and Right move through the pictures, and Escape closes it", async () => {
    const app = await open("./overlays.tsx", opts);
    await app.press("role:button[Probe open]");
    await app.waitFor("text:Probe pic a");
    await app.press("role:button[Next image]");
    await app.waitFor("text:got=change 1");
    await app.waitFor("text:Probe pic b");
    await app.press("role:button[Previous image]");
    await app.waitFor("text:got=change 0");
    await app.keyboard.press("escape");
    await app.waitFor("text:got=close");
  });

  test("a closed lightbox leaves the arrow keys alone; an empty one shows no count", async () => {
    const app = await open("./overlays.tsx", opts);
    await app.keyboard.press("right");
    await app.waitFor("text:got=outside right");
    await app.press("role:button[Probe open]");
    await app.keyboard.press("right");
    await app.waitFor("text:got=change 1");
    const empty = await open("./overlays.tsx", { ...opts, host: { params: { only: "LightboxEmpty" } } });
    await empty.waitFor("role:button[Close]");
    if (empty.shows("label:, Image 1 of 0")) throw new Error("an empty lightbox still reports a count");
  });
});
