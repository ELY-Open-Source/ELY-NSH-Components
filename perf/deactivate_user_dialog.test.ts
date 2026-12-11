import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1099 DeactivateUserDialog: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1099" } });
  await measure(app, "1099 DeactivateUserDialog mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1099 DEACTIVATEUSERDIALOG");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
