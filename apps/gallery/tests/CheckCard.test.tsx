import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("CheckCard", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "CheckCard" } } });
    await app.waitFor("label:Stems");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./toggles.tsx", opts("CheckCard"));
    await app.keyboard.press("tab");
    await app.keyboard.press("tab");
    await app.keyboard.press("space");
    await app.waitFor("text:card=Bass");
    await app.press("role:checkbox[Drums]");
    await app.waitFor("text:card=Drums,Bass");
  });
});
