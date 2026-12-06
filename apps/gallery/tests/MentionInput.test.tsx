import { describe, open, test } from "nsh/test";

const opts = { platform: "macos" as const, width: 900, height: 900, storage: { only: "MentionInput" } };

describe("MentionInput", () => {
  test("role, label and keyboard: @ lists names, Down and Return pick one", async () => {
    const app = await open("./editors.tsx", opts);
    await app.type("label:Probe mention", "@ma");
    await app.waitFor("label:@Mara");
    await app.waitFor("label:@Omar");
    await app.keyboard.press("down");
    await app.keyboard.press("enter");
    await app.waitFor("text:got=mention:Marek");
    await app.waitFor("text:text=ping @Marek ");
    await app.waitFor("label:@Mara", { state: "gone" });
  });

  test("a press picks a name, Escape closes the list", async () => {
    const app = await open("./editors.tsx", opts);
    await app.type("label:Probe mention", "@le");
    await app.press("label:@Lena");
    await app.waitFor("text:text=ping @Lena ");
    await app.type("label:Probe mention", "@o");
    await app.waitFor("label:@Omar");
    await app.keyboard.press("escape");
    await app.waitFor("label:@Omar", { state: "gone" });
  });

  test("the gallery demo mounts", async () => {
    const app = await open("./stage.tsx", { storage: { demo: "MentionInput" } });
    await app.waitFor("label:/^Message/");
  });
});
