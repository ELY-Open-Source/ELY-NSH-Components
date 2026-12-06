import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("NativeSelect", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "NativeSelect" } } });
    await app.waitFor("label:Sample rate");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./selects.tsx", opts("NativeSelect"));
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:96");
    await app.keyboard.press("down");
    await app.keyboard.press("enter");
    await app.waitFor("text:rate=96");
  });
});
