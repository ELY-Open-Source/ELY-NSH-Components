import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("CheckboxGroup", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "CheckboxGroup" } } });
    await app.waitFor("label:Channels");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./toggles.tsx", opts("CheckboxGroup"));
    await app.keyboard.press("tab");
    await app.keyboard.press("space");
    await app.waitFor("text:bus=A");
    await app.keyboard.press("tab");
    await app.keyboard.press("tab");
    await app.keyboard.press("space");
    await app.waitFor("text:bus=A,C");
    await app.press("role:checkbox[A]");
    await app.waitFor("text:bus=C");
  });
});
