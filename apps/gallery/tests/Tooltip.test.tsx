import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } }, clock: {} });

describe("Tooltip", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Tooltip" } }, clock: {} });
    await app.waitFor("role:button[Solo]");
  });

  test("shows its words when the pointer rests on its control", async () => {
    const app = await open("./feedback.tsx", opts("Tooltip"));
    await app.hover("role:button[Probe trigger]");
    await app.waitFor("text:Probe tip");
  });

  test("keyboard focus on its control shows its words", async () => {
    const app = await open("./feedback.tsx", opts("Tooltip"));
    await app.keyboard.press("tab");
    await app.waitFor("text:Probe tip");
  });

  test("its control keeps its own keyboard", async () => {
    const app = await open("./feedback.tsx", opts("Tooltip"));
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:pressed=1");
  });

  test("a resting pointer keeps it shown after keyboard focus leaves", async () => {
    const app = await open("./feedback.tsx", opts("TooltipPair"));
    await app.keyboard.press("tab");
    await app.waitFor("text:Probe tip");
    await app.hover("role:button[Probe trigger]");
    await app.wait(750);
    await app.keyboard.press("tab");
    await app.wait(300);
    if (!app.shows("text:Probe tip")) throw new Error("hint hid under a resting pointer");
  });

  test("a press hides it until the pointer leaves", async () => {
    const app = await open("./feedback.tsx", opts("TooltipPair"));
    await app.hover("role:button[Probe trigger]");
    await app.waitFor("text:Probe tip");
    await app.press("role:button[Probe trigger]");
    await app.waitUntil(() => !app.shows("text:Probe tip"));
  });

  test("a press keeps it hidden when focus leaves while the pointer stays", async () => {
    const app = await open("./feedback.tsx", opts("TooltipPair"));
    await app.keyboard.press("tab");
    await app.hover("role:button[Probe trigger]");
    await app.wait(750);
    await app.press("role:button[Probe trigger]");
    await app.waitUntil(() => !app.shows("text:Probe tip"));
    await app.keyboard.press("tab");
    await app.wait(750);
    if (app.shows("text:Probe tip")) throw new Error("hint came back before the pointer left");
  });
});
