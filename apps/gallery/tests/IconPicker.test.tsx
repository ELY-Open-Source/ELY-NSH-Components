import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("IconPicker", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "IconPicker" } } });
    await app.waitFor("label:Icon");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./selects.tsx", opts("IconPicker"));
    await app.keyboard.press("tab");
    await app.keyboard.press("right");
    await app.waitFor("text:icon=Play");
    await app.press("role:radio[Stop]");
    await app.waitFor("text:icon=Stop");
  });
});
