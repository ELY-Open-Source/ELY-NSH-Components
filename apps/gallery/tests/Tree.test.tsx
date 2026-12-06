import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("Tree", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Tree" } } });
    await app.waitFor("label:/./");
  });

  test("the arrows select an item and Return acts on a leaf", async () => {
    const app = await open("./boards.tsx", opts("Tree"));
    await app.waitFor("text:Probe leaf a");
    await app.keyboard.press("tab");
    await app.keyboard.press("down");
    await app.waitFor("text:got=change f");
    await app.keyboard.press("down");
    await app.waitFor("text:/got=change f\/a/");
    await app.keyboard.press("enter");
    await app.waitFor("text:/got=action f\/a/");
  });
});
