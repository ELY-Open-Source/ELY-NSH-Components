import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("NumberField", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "NumberField" } } });
    await app.waitFor("label:Tempo");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./numbers.tsx", opts("NumberField"));
    await app.keyboard.press("tab");
    await app.keyboard.press("up");
    await app.waitFor("text:qty=5");
    await app.type("label:Qty", "12");
    await app.keyboard.press("enter");
    await app.waitFor("text:qty=10");
  });
});
