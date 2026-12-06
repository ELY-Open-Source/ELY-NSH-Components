import { describe, open, test } from "nsh/test";

const opts = (only: string, platform: "macos" | "ios" = "macos") => ({ platform, width: 900, height: 900, host: { params: { only } } });

describe("Tour", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Tour" } } });
    await app.waitFor("role:button[Start tour]");
  });

  test("Next, Back and Done walk the steps", async () => {
    const app = await open("./overlays.tsx", opts("Tour"));
    await app.press("role:button[Probe open]");
    await app.waitFor("text:Probe step a");
    await app.waitFor("text:1 of 2");
    await app.press("role:button[Next]");
    await app.waitFor("text:got=step 1");
    await app.waitFor("text:Probe step b");
    await app.press("role:button[Back]");
    await app.waitFor("text:got=step 0");
    await app.press("role:button[Next]");
    await app.press("role:button[Done]");
    await app.waitFor("text:got=close");
  });
});
