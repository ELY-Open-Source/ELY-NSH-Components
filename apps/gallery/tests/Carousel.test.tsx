import { describe, open, test } from "nsh/test";

const opts = { platform: "macos" as const, width: 900, height: 900, storage: { only: "Carousel" } };

describe("Carousel", () => {
  describe("pointer", () => {
    test("its demo mounts: a named group on its first slide", async () => {
      const app = await open("./stage.tsx", { storage: { demo: "Carousel" } });
      await app.waitFor("role:group[Studio prints]");
      await app.waitFor("label:/Slide 1 of 3/");
    });

    test("a swipe past a fifth of the width moves on; a short one stays", async () => {
      const app = await open("./players.tsx", opts);
      await app.waitFor("label:/Slide 1 of 3/");
      await app.drag("role:group[Probe]", { x: -200, y: 0 });
      await app.waitFor("text:slide=1");
      // A short pan back stays on the second slide, so the next long swipe reaches the third.
      await app.drag("role:group[Probe]", { x: 30, y: 0 });
      await app.drag("role:group[Probe]", { x: -200, y: 0 });
      await app.waitFor("text:slide=2");
    });

    test("on a 320pt phone with ten slides the next arrow stays on screen up to the last slide", async () => {
      const app = await open("./players.tsx", { platform: "ios", width: 320, height: 700, storage: { only: "Carousel10" } });
      await app.waitFor("label:/Slide 1 of 10/");
      for (let n = 1; n <= 9; n++) {
        await app.press("label:Next slide");
        await app.waitFor(`text:slide=${n}`);
      }
    });
  });

  describe("keyboard", () => {
    test("arrows step while focused; the next arrow moves on", async () => {
      const app = await open("./players.tsx", opts);
      await app.waitFor("label:/Slide 1 of 3/");
      await app.keyboard.press("tab");
      await app.keyboard.press("right");
      await app.waitFor("text:slide=1");
      await app.press("label:Next slide");
      await app.waitFor("text:slide=2");
      await app.press("label:Previous slide");
      await app.waitFor("text:slide=1");
    });
  });
});
