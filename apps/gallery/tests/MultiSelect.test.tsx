import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("MultiSelect", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "MultiSelect" } } });
    await app.waitFor("label:Effects");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./selects.tsx", opts("MultiSelect"));
    await app.keyboard.press("tab");
    await app.keyboard.press("down");
    await app.keyboard.press("enter");
    await app.waitFor("text:fx=Reverb");
    await app.keyboard.press("down");
    await app.keyboard.press("enter");
    await app.waitFor("text:fx=Reverb,Delay");
  });
});
