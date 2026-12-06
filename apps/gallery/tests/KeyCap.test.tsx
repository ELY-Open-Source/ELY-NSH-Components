import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("KeyCap", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "KeyCap" } } });
    await app.waitFor("role:button[Esc]");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./buttons.tsx", opts("KeyCap"));
    await app.press("role:button[Esc]");
    await app.waitFor("text:key=1");
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:key=2");
  });
});
