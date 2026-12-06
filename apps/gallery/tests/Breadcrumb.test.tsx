import { describe, open, test } from "nsh/test";

const opts = (only: string, platform: "macos" | "ios" = "macos") => ({ platform, width: 900, height: 800, host: { params: { only } }, clock: {} });

describe("Breadcrumb", () => {
  test("its demo mounts, a named navigation", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Breadcrumb" } }, clock: {} });
    await app.waitFor("role:navigation[Breadcrumb]");
  });

  test("a step above the current page reports its place; the current page reports nothing", async () => {
    const app = await open("./nav.tsx", opts("Breadcrumb"));
    await app.press("role:link[Probe here]");
    await app.wait(100);
    await app.waitFor("text:got=none");
    await app.press("role:link[Probe mid]");
    await app.waitFor("text:got=select 1");
  });

  test("the keyboard reaches and opens a step", async () => {
    const app = await open("./nav.tsx", opts("Breadcrumb"));
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:got=select 0");
  });
});
