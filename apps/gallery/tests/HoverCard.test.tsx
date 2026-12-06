import { describe, open, test } from "nsh/test";

const opts = (only: string, platform: "macos" | "ios" = "macos") => ({ platform, width: 900, height: 900, host: { params: { only } }, clock: {} });

describe("HoverCard", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "HoverCard" } }, clock: {} });
    await app.waitFor("role:button[Mara Linden]");
  });

  test("keyboard focus opens it", async () => {
    const app = await open("./overlays.tsx", opts("HoverCard"));
    await app.keyboard.press("tab");
    await app.keyboard.press("tab");
    await app.waitFor("text:Probe card");
    await app.waitFor("text:got=open true");
  });

  test("focus keeps it open after the pointer leaves", async () => {
    const app = await open("./overlays.tsx", opts("HoverCard"));
    await app.keyboard.press("tab");
    await app.keyboard.press("tab");
    await app.waitFor("text:Probe card");
    await app.hover("role:button[Probe name]");
    await app.hover("role:button[Probe away]");
    await app.wait(800);
    if (!app.shows("text:Probe card")) throw new Error("the card closed while focus stayed");
  });

  test("Tab from the trigger into the card keeps it open", async () => {
    const app = await open("./overlays.tsx", opts("HoverCard"));
    await app.keyboard.press("tab");
    await app.keyboard.press("tab");
    await app.waitFor("text:Probe card");
    await app.keyboard.press("tab");
    await app.wait(800);
    if (!app.shows("text:Probe card")) throw new Error("the card closed when focus moved into it");
  });

  test("focus arriving after the pointer leaves, before the close delay, keeps it open", async () => {
    const app = await open("./overlays.tsx", opts("HoverCard"));
    await app.keyboard.press("tab");
    await app.hover("role:button[Probe name]");
    await app.waitFor("text:Probe card");
    await app.hover("role:button[Probe away]");
    await app.keyboard.press("tab");
    await app.wait(800);
    if (!app.shows("text:Probe card")) throw new Error("the card closed with focus on its trigger");
  });
});
