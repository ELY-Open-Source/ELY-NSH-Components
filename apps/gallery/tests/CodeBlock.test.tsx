import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("CodeBlock", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "CodeBlock" } } });
    await app.waitFor("role:button[Copy code]");
  });

  test("the copy action is a named button the keyboard reaches", async () => {
    const app = await open("./display.tsx", opts("CodeBlock"));
    await app.waitFor("role:button[Copy code]");
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:copied=1");
  });
});
