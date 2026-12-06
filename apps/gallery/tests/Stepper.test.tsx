import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("Stepper", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Stepper" } } });
    await app.waitFor("label:Channels");
  });

  test("role, label and keyboard: one spin button that its keys step", async () => {
    const app = await open("./numbers.tsx", opts("Stepper"));
    await app.waitFor("role:spinbutton[Steps]");
    await app.keyboard.press("tab");
    await app.keyboard.press("up");
    await app.waitFor("text:steps=3");
    await app.keyboard.press("down");
    await app.keyboard.press("down");
    await app.waitFor("text:steps=1");
  });

  test("from an empty field Up lands where NSH starts: 0 plus a step, held to min", async () => {
    const app = await open("./numbers.tsx", opts("StepperEmpty"));
    await app.keyboard.press("tab");
    await app.keyboard.press("up");
    await app.waitFor("text:lanes=1");
  });

  test("a step finer than six places still steps", async () => {
    const app = await open("./numbers.tsx", opts("StepperTiny"));
    await app.keyboard.press("tab");
    await app.keyboard.press("up");
    await app.waitFor("text:tiny=1e-7");
  });
});
