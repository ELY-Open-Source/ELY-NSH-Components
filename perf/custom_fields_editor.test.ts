import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1133 CustomFieldsEditor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1133" } });
  await measure(app, "1133 CustomFieldsEditor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1133 CUSTOMFIELDSEDITOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
