import { describe, open, test } from "nsh/test";

const opts = (only: string, platform: "macos" | "ios" = "macos") => ({ platform, width: 900, height: 800, host: { params: { only } } });

describe("Anchor", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Anchor" } } });
    await app.waitFor("role:link[Master bus]");
  });

  test("a press reports its section", async () => {
    const app = await open("./nav.tsx", opts("Anchor"));
    await app.press("role:link[Probe anchor]");
    await app.waitFor("text:got=open #probe");
  });

  test("the keyboard opens it", async () => {
    const app = await open("./nav.tsx", opts("Anchor"));
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:got=open #probe");
  });
});
