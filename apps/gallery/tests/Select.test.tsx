import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, storage: { only } });

describe("Select", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { storage: { demo: "Select" } });
    await app.waitFor("label:Output");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./selects.tsx", opts("Select"));
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:Cue");
    await app.keyboard.press("down");
    await app.keyboard.press("enter");
    await app.waitFor("text:out=Cue");
  });
});
