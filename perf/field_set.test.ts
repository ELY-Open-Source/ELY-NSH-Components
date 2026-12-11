import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0123 FieldSet: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0123" } });
  await measure(app, "0123 FieldSet mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0123 FIELDSET");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
