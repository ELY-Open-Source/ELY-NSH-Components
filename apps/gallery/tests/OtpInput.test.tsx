import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, storage: { only } });

describe("OtpInput", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { storage: { demo: "OtpInput" } });
    await app.waitFor("label:Code");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./inputs.tsx", opts("OtpInput"));
    await app.keyboard.press("tab");
    await app.type("label:Code", "123456");
    await app.waitFor("text:code=123456");
    await app.waitFor("text:done=123456");
  });
});
