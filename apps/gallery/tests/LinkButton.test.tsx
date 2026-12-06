import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("LinkButton", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "LinkButton" } } });
    await app.waitFor("role:button[Changelog]");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./buttons.tsx", opts("LinkButton"));
    await app.press("role:button[Changelog]");
    await app.waitFor("text:link=1");
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:link=2");
  });
});
