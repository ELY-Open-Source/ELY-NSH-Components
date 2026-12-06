import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("Combobox", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Combobox" } } });
    await app.waitFor("label:Instrument");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./selects.tsx", opts("Combobox"));
    await app.type("label:Instrument", "ba");
    await app.waitFor("text:Bass");
    await app.keyboard.press("down");
    await app.keyboard.press("enter");
    await app.waitFor("text:inst=Bass");
  });
});
