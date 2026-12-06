import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } }, clock: {} });

describe("Slider", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Slider" } }, clock: {} });
    await app.waitFor("label:Volume");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./numbers.tsx", opts("Slider"));
    await app.keyboard.press("tab");
    await app.keyboard.press("right");
    await app.waitFor("text:level=51");
    await app.keyboard.press("home");
    await app.waitFor("text:level=0");
  });

  test("a drag on the cap settles on the detent it reached", async () => {
    const app = await open("./numbers.tsx", opts("Slider"));
    await app.drag("label:Level", { x: 40, y: 0 });
    await app.waitFor("text:level=70");
    await app.drag("label:Level", { x: -400, y: 0 });
    await app.waitFor("text:level=0");
  });

  test("keys ask from the app's value; a rejected change is asked again, not stacked", async () => {
    const app = await open("./numbers.tsx", opts("SliderRejecting"));
    await app.keyboard.press("tab");
    await app.keyboard.press("right");
    await app.waitFor("text:asked=51");
    await app.keyboard.press("right");
    await app.wait(100);
    if (app.texts().includes("asked=52")) throw new Error("a rejected step stacked on its own value");
  });

  test("a disabled slider takes no keys and no focus", async () => {
    const app = await open("./numbers.tsx", opts("SliderDisabled"));
    await app.waitFor("role:adjustable[Locked]");
    await app.keyboard.press("tab");
    await app.keyboard.press("right");
    await app.wait(100);
    if (!app.texts().includes("asked=null")) throw new Error("a disabled slider changed");
  });
});
