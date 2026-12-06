import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("TreeSelect", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "TreeSelect" } } });
    await app.waitFor("label:File");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./selects.tsx", opts("TreeSelect"));
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("role:tree[File]");
    await app.keyboard.press("right");
    await app.waitFor("text:Kick");
    await app.keyboard.press("down");
    await app.keyboard.press("enter");
    await app.waitFor("text:file=kick");
    await app.press("label:File");
    await app.press("text:Synths");
    await app.press("text:Pad");
    await app.waitFor("text:file=pad");
  });

  test("on a phone a tap on the tree item chooses the leaf, the current one too", async () => {
    const app = await open("./selects.tsx", { platform: "ios" as const, width: 375, height: 815, host: { params: { only: "TreeSelect" } } });
    await app.press("label:File");
    await app.press("role:treeitem[Synths]");
    await app.press("role:treeitem[Pad]");
    await app.waitFor("text:file=pad");
    await app.waitFor("role:tree[File]", { state: "gone" });
    await app.press("label:File");
    await app.press("role:treeitem[Synths]");
    await app.press("role:treeitem[Pad]");
    await app.waitFor("role:tree[File]", { state: "gone" });
  });
});
