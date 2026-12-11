import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0687 ProductEditor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0687" } });
  await measure(app, "0687 ProductEditor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0687 PRODUCTEDITOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
