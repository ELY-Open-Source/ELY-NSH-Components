import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });
const tabs = async (app: any, n: number) => { for (let i = 0; i < n; i++) await app.keyboard.press("tab"); };

describe("DateTimePicker", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "DateTimePicker" } } });
    await app.waitFor("label:/./");
  });

  test("role, label and keyboard: the time under the calendar changes the value and the popup stays", async () => {
    const app = await open("./dates.tsx", opts("DateTimePicker"));
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:5");
    await tabs(app, 6);
    await app.keyboard.press("up");
    await app.waitFor('text:stamp="2026-12-05T10:30:00"');
    await app.waitFor("text:5");
  });

  test("its trigger reads the field name and the current value", async () => {
    const app = await open("./dates.tsx", opts("DateTimePicker"));
    await app.waitFor("label:/^Release, 2026-12-05 09:30/");
  });

  test("a time set before any date joins the date picked next", async () => {
    const app = await open("./dates.tsx", opts("DateTimeEmpty"));
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await tabs(app, 6);
    await app.keyboard.press("up");
    await app.keyboard.press("shift+tab");
    await app.keyboard.press("enter");
    await app.waitFor('text:/^blank="[0-9]{4}-[0-9]{2}-[0-9]{2}T01:00/');
  });
});
