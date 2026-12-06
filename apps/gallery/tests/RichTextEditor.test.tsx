import { describe, open, test } from "nsh/test";

const opts = { platform: "macos" as const, width: 900, height: 900, storage: { only: "RichTextEditor" } };

describe("RichTextEditor", () => {
  test("role, label and keyboard: the format toolbar and typing round-trip Markdown", async () => {
    const app = await open("./editors.tsx", opts);
    await app.waitFor("label:/Probe rich, Formatting/");
    await app.waitFor("role:button[Bold]");
    await app.type("label:/^Probe rich$/", " mix");
    await app.waitFor("text:/got=rich:.*mix/");
  });

  test("the gallery demo mounts", async () => {
    const app = await open("./stage.tsx", { storage: { demo: "RichTextEditor" } });
    await app.waitFor("label:/^Session notes/");
  });
});
