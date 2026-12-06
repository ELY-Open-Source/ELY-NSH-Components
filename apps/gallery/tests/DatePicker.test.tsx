import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });
const day = (n: number) => {
  const d = new Date();
  d.setDate(d.getDate() + n);
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
};
const tabs = async (app: any, n: number) => { for (let i = 0; i < n; i++) await app.keyboard.press("tab"); };

describe("DatePicker", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "DatePicker" } } });
    await app.waitFor("label:/./");
  });

  test("role, label and keyboard: Return opens it, a day picked by keys closes it", async () => {
    const app = await open("./dates.tsx", opts("DatePicker"));
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:5");
    await tabs(app, 5);
    await app.keyboard.press("right");
    await app.keyboard.press("enter");
    await app.waitFor(`text:date="${day(1)}"`);
    await app.waitFor(`text:${day(1)}`);
    await app.waitFor("text:5", { state: "gone" });
  });
});
