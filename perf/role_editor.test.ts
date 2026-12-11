import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1085 RoleEditor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1085" } });
  await measure(app, "1085 RoleEditor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1085 ROLEEDITOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
