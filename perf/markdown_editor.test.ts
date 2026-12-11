import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0256 MarkdownEditor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0256" } });
  await measure(app, "0256 MarkdownEditor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0256 MARKDOWNEDITOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
