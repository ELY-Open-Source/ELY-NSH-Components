import { describe, open, test } from "nsh/test";

const opts = { platform: "macos" as const, width: 900, height: 900, storage: { only: "FindReplace" } };

describe("FindReplace", () => {
  test("role, label and keyboard: Return steps through the matches, the count follows", async () => {
    const app = await open("./editing.tsx", opts);
    await app.waitFor("role:group[Probe find]");
    await app.type("label:Find", "kick");
    await app.waitFor("text:1/2");
    await app.type("label:Find", "\n");
    await app.waitFor("text:got=select:11,15");
    await app.waitFor("text:2/2");
    await app.press("role:button[Next match]");
    await app.waitFor("text:got=select:0,4");
  });

  test("Replace all rewrites every match; Match case narrows them", async () => {
    const app = await open("./editing.tsx", opts);
    await app.type("label:Find", "KICK");
    await app.waitFor("text:1/2");
    await app.press("role:button[Match case]");
    await app.waitFor("text:No matches");
    await app.press("role:button[Match case]");
    await app.type("label:Replace", "tom");
    await app.press("role:button[Replace all]");
    await app.waitFor("text:got=replace:tom snare tom");
    await app.waitFor("text:No matches");
  });

  test("the gallery demo mounts", async () => {
    const app = await open("./stage.tsx", { storage: { demo: "FindReplace" } });
    await app.waitFor("role:group[Session notes]");
  });
});
