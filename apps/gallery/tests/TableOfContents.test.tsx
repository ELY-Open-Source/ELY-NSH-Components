import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("TableOfContents", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "TableOfContents" } } });
    await app.waitFor("label:/./");
  });

  test("Tab reaches a section and Return opens it", async () => {
    const app = await open("./navs.tsx", opts("TableOfContents"));
    await app.keyboard.press("tab");
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:got=open #b");
  });
});
