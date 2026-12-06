import { describe, open, test } from "nsh/test";

describe("VideoFrame", () => {
  test("its demo mounts, named for screen readers", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "VideoFrame" } } });
    await app.waitFor("text:OSCILLOSCOPE TRACE");
    await app.waitFor("role:button[Play]");
  });

  test("keyboard: Tab reaches play, Return toggles it to pause", async () => {
    const app = await open("./stage.tsx", { platform: "macos", host: { params: { demo: "VideoFrame" } } });
    await app.waitFor("role:button[Play]");
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("role:button[Pause]");
  });
});
