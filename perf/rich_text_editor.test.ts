import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0255 RichTextEditor: mounts and switches themes", async () => {
  const app = await open("../App.tsx");
  await measure(app, "0255 RichTextEditor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0255 RICHTEXTEDITOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
