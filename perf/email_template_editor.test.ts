import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1135 EmailTemplateEditor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1135" } });
  await measure(app, "1135 EmailTemplateEditor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1135 EMAILTEMPLATEEDITOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
