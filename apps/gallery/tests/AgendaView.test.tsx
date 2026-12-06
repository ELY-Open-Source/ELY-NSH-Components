import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });
const tabs = async (app: any, n: number) => { for (let i = 0; i < n; i++) await app.keyboard.press("tab"); };

describe("AgendaView", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "AgendaView" } } });
    await app.waitFor("label:/./");
  });

  test("role, label and keyboard: rows by day are Tab stops; no events read the empty state", async () => {
    const app = await open("./dates.tsx", opts("AgendaView"));
    await app.waitFor("text:2026-12-08");
    await tabs(app, 3);
    await app.keyboard.press("enter");
    await app.waitFor('text:pressed="master"');
    const empty = await open("./dates.tsx", opts("AgendaEmpty"));
    await empty.waitFor("text:No events");
  });

  test("100,000 events mount only the rows in view", async () => {
    const app = await open("./dates.tsx", opts("AgendaLarge"));
    await app.waitFor("text:E0");
    const texts = await app.texts();
    expect(texts.filter((t: string) => /^E\d+$/.test(t)).length).toBeLessThan(200);
  });
});
