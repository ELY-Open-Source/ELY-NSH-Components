import { describe, open, test } from "nsh/test";

const opts = (only: string, platform: "macos" | "ios" = "macos") => ({ platform, width: 900, height: 900, host: { params: { only } }, clock: {} });

describe("AlertDialog", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "AlertDialog" } }, clock: {} });
    await app.waitFor("role:button[Delete take]");
  });

  test("the confirming button confirms; Cancel closes", async () => {
    const app = await open("./overlays.tsx", opts("AlertDialog"));
    await app.press("role:button[Probe open]");
    await app.press("role:button[Probe yes]");
    await app.waitFor("text:got=confirm");
    await app.press("role:button[Probe open]");
    await app.press("role:button[Cancel]");
    await app.waitFor("text:got=close");
  });

  test("it is a group named by its title, its answers reachable inside", async () => {
    const app = await open("./overlays.tsx", opts("AlertDialog"));
    await app.press("role:button[Probe open]");
    await app.waitFor("role:group[Probe panel]");
    await app.waitFor("role:button[Probe yes]");
  });

  test("a swipe down on a phone does not close it", async () => {
    const app = await open("./overlays.tsx", opts("AlertDialog", "ios"));
    await app.press("role:button[Probe open]");
    await app.waitFor("text:Probe content");
    await app.drag("text:Probe content", { x: 0, y: 140 });
    await app.wait(400);
    if (app.shows("text:got=close")) throw new Error("an alert closed by a swipe");
    await app.press("role:button[Cancel]");
    await app.waitFor("text:got=close");
  });
});
