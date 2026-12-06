import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("Cascader", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Cascader" } } });
    await app.waitFor("label:Sound");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./selects.tsx", opts("Cascader"));
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("role:button[Synths]");
    await app.press("role:button[Synths]");
    await app.press("role:button[Pad]");
    await app.waitFor("text:sound=pad");
  });
});
