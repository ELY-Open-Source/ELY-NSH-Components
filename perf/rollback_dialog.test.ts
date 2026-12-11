import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1190 RollbackDialog: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1190" } });
  await measure(app, "1190 RollbackDialog mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1190 ROLLBACKDIALOG");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
