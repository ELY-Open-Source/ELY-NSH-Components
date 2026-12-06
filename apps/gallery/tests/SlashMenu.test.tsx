import { describe, open, test } from "nsh/test";

const opts = { platform: "macos" as const, width: 900, height: 900, storage: { only: "SlashMenu" } };

describe("SlashMenu", () => {
  test("role, label and keyboard: / lists commands, Down and Return run one", async () => {
    const app = await open("./editing.tsx", opts);
    await app.type("label:Probe slash", "/");
    await app.waitFor("label:/Heading");
    await app.waitFor("label:/Quote");
    await app.keyboard.press("down");
    await app.keyboard.press("enter");
    await app.waitFor("text:got=command:List");
    await app.waitFor("label:/Heading", { state: "gone" });
  });

  test("Escape closes the list", async () => {
    const app = await open("./editing.tsx", opts);
    await app.type("label:Probe slash", "/qu");
    await app.waitFor("label:/Quote");
    await app.keyboard.press("escape");
    await app.waitFor("label:/Quote", { state: "gone" });
  });

  test("the gallery demo mounts", async () => {
    const app = await open("./stage.tsx", { storage: { demo: "SlashMenu" } });
    await app.waitFor("label:Insert block");
  });
});
