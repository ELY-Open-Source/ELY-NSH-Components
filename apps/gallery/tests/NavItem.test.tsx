import { describe, open, test } from "nsh/test";

const opts = (only: string, platform: "macos" | "ios" = "macos") => ({ platform, width: 900, height: 800, host: { params: { only } } });

describe("NavItem", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "NavItem" } } });
    await app.waitFor("role:link[Mixer]");
  });

  test("a press reports its href", async () => {
    const app = await open("./nav.tsx", opts("NavItem"));
    await app.press("role:link[Probe nav]");
    await app.waitFor("text:got=open probe");
  });

  test("the keyboard opens it", async () => {
    const app = await open("./nav.tsx", opts("NavItem"));
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:got=open probe");
  });
});
