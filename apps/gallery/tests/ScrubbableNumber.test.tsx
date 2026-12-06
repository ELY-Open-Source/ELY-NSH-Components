import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("ScrubbableNumber", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "ScrubbableNumber" } } });
    await app.waitFor("label:Release");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./numbers.tsx", opts("ScrubbableNumber"));
    await app.keyboard.press("tab");
    await app.keyboard.press("right");
    await app.waitFor("text:scrub=70");
    await app.keyboard.press("end");
    await app.waitFor("text:scrub=100");
  });

  test("a drag right settles on the detent it reached", async () => {
    const app = await open("./numbers.tsx", opts("ScrubbableNumber"));
    await app.drag("label:Scrub", { x: 40, y: 0 });
    await app.waitFor("text:scrub=80");
    await app.drag("label:Scrub", { x: -400, y: 0 });
    await app.waitFor("text:scrub=0");
  });
});
