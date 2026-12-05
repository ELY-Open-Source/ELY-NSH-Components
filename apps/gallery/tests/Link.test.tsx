import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, storage: { only } });

describe("Link", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { storage: { demo: "Link" } });
    await app.waitFor("role:link[Open session log]");
  });

  test("a link the keyboard opens", async () => {
    const app = await open("./display.tsx", opts("Link"));
    await app.waitFor("role:link[Probe link]");
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:opened=https://example.com/probe");
  });

  test("a short link is a 44 pt target on phones", async () => {
    const app = await open("./display.tsx", { platform: "ios", width: 375, height: 815, storage: { only: "LinkSize" } });
    await app.waitFor("text:link=44x44");
  });
});
