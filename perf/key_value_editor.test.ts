import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0136 KeyValueEditor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0136" } });
  await measure(app, "0136 KeyValueEditor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0136 KEYVALUEEDITOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
