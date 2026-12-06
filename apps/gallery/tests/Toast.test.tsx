import { describe, open, test } from "nsh/test";

const opts = (only: string, platform: "macos" | "ios" = "macos") => ({ platform, width: 900, height: 1400, host: { params: { only } } });

describe("Toast", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Toast" } } });
    await app.waitFor("role:button[Export stems]");
  });

  test("closes by itself after its time and leaves the tree; a second open closes too", async () => {
    const app = await open("./feedback.tsx", opts("Toast"));
    await app.press("role:button[Probe show]");
    await app.waitFor("text:Probe toast");
    await app.waitFor("text:closed=1", { timeout: 3000 });
    await app.waitUntil(() => !app.shows("text:Probe toast"));
    await app.press("role:button[Probe show]");
    await app.waitFor("text:Probe toast");
    await app.waitFor("text:closed=2", { timeout: 3000 });
    await app.waitUntil(() => !app.shows("text:Probe toast"));
  });

  test("an open toast's alert says its current message", async () => {
    const app = await open("./feedback.tsx", opts("ToastUpdate"));
    await app.waitFor("role:alert[First message]");
    await app.press("role:button[Probe update]");
    await app.waitFor("role:alert[Updated message]");
    if (app.shows("role:alert[First message]")) throw new Error("alert kept the opening message");
  });

  test("Escape closes it and it leaves the tree", async () => {
    const app = await open("./feedback.tsx", opts("Toast"));
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:Probe toast");
    await app.keyboard.press("escape");
    await app.waitFor("text:closed=1");
    await app.waitUntil(() => !app.shows("text:Probe toast"));
  });

  test("on a phone its always-shown Dismiss closes it and both leave the tree", async () => {
    const app = await open("./feedback.tsx", opts("Toast", "ios"));
    await app.press("role:button[Probe show]");
    await app.press("role:button[Dismiss]");
    await app.waitFor("text:closed=1");
    await app.waitUntil(() => !app.shows("text:Probe toast") && !app.shows("role:button[Dismiss]"));
  });
});
