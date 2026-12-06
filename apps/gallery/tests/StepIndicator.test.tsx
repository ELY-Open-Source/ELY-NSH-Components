import { describe, expect, open, test } from "nsh/test";

const opts = (only: string, platform: "macos" | "ios" = "macos") => ({ platform, width: platform === "ios" ? 375 : 900, height: platform === "ios" ? 815 : 800, host: { params: { only } }, clock: {} });

describe("StepIndicator", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "StepIndicator" } }, clock: {} });
    await app.waitFor("role:button[Step 2 of 4]");
  });

  test("a press on a step reports its number", async () => {
    const app = await open("./nav.tsx", opts("StepIndicator"));
    await app.press("role:button[Step 4 of 4]");
    await app.waitFor("text:step=4");
  });

  test("the keyboard presses a step", async () => {
    const app = await open("./nav.tsx", opts("StepIndicator"));
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:step=1");
  });

  test("no steps shows no step", async () => {
    const app = await open("./nav.tsx", opts("StepZero"));
    await app.wait(200);
    expect(app.shows("role:button[Step 1 of 0]")).toBe(false);
  });

  test("five steps fit a 320 pt phone column", async () => {
    const app = await open("./nav.tsx", { platform: "ios", width: 375, height: 815, host: { params: { only: "StepFive" } }, clock: {} });
    await app.waitUntil(() => app.texts().some((t) => /^got=steps (\d+)$/.test(t) && Number(t.slice(10)) <= 320));
  });
});
