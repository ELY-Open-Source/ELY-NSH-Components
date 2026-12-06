import { describe, open, test } from "nsh/test";

const opts = { platform: "macos" as const, width: 900, height: 900, storage: { only: "MarkdownEditor" } };

describe("MarkdownEditor", () => {
  test("role, label and keyboard: typing in the source updates the Markdown", async () => {
    const app = await open("./editors.tsx", opts);
    await app.waitFor("label:/Probe md/");
    await app.type("label:/Probe md/", " now");
    await app.waitFor("text:/md=.*now/");
  });

  test("the gallery demo mounts", async () => {
    const app = await open("./stage.tsx", { storage: { demo: "MarkdownEditor" } });
    await app.waitFor("label:/^Mix notes/");
  });
});
