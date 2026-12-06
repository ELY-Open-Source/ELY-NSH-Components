import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } }, clock: {} });

describe("RangeSlider", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "RangeSlider" } }, clock: {} });
    await app.waitFor("label:Loop range, End");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./numbers.tsx", opts("RangeSlider"));
    await app.keyboard.press("tab");
    await app.keyboard.press("right");
    await app.waitFor("text:band=[30,80]");
    await app.keyboard.press("tab");
    await app.keyboard.press("left");
    await app.waitFor("text:band=[30,70]");
  });

  test("without a value it has two caps over the whole range and reports a sorted pair", async () => {
    const app = await open("./numbers.tsx", opts("RangeSliderBare"));
    await app.waitFor("label:Span, Start");
    await app.waitFor("label:Span, End");
    await app.keyboard.press("tab");
    await app.keyboard.press("right");
    await app.waitFor("text:span=[1,100]");
  });

  test("caps never cross: End stops at Start and Start at End", async () => {
    const app = await open("./numbers.tsx", opts("RangeSlider"));
    await app.keyboard.press("tab");
    await app.keyboard.press("tab");
    await app.keyboard.press("home");
    await app.waitFor("text:band=[20,20]");
    await app.keyboard.press("shift+tab");
    await app.keyboard.press("end");
    await app.wait(100);
    if (!app.texts().includes("band=[20,20]")) throw new Error("Start crossed End");
  });
});
