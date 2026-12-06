import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("LogViewer", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "LogViewer" } } });
    await app.waitFor("label:/./");
  });

  test("it opens at the newest of a thousand lines, built only in view", async () => {
    const app = await open("./reports.tsx", opts("LogViewer"));
    await app.waitFor("label:/Probe line 999$/");
    expect(app.shows("label:/Probe line 10$/")).toBe(false);
  });

  test("scrolled away from the end, a button brings the newest line back", async () => {
    const app = await open("./reports.tsx", opts("LogViewer"));
    await app.waitFor("label:/Probe line 999$/");
    await app.scroll("role:region[Probe log]", -4000);
    await app.waitFor("label:/Probe line 999$/", { state: "gone" });
    await app.press("role:button[Jump to latest]");
    await app.waitFor("label:/Probe line 999$/");
  });

  test("filled after it mounts empty, it starts at the newest line", async () => {
    const app = await open("./reports.tsx", opts("LogLive"));
    await app.press("role:button[Probe fill]");
    await app.waitFor("label:/Probe line 999$/");
  });

  test("the jump button leaves with the lines when the log is cleared", async () => {
    const app = await open("./reports.tsx", opts("LogLive"));
    await app.press("role:button[Probe fill]");
    await app.waitFor("label:/Probe line 999$/");
    await app.scroll("role:region[Probe log]", -4000);
    await app.waitFor("role:button[Jump to latest]");
    await app.press("role:button[Probe clear]");
    await app.waitFor("role:button[Jump to latest]", { state: "gone" });
  });

  test("with lines it is a Tab stop on a desktop", async () => {
    const app = await open("./reports.tsx", opts("LogLive"));
    await app.press("role:button[Probe fill]");
    await app.waitFor("label:/Probe line 999$/");
    for (let i = 0; i < 4; i++) await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:got=after");
  });
});
