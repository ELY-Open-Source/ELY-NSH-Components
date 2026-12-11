import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2553 PermissionPrompt: mounts and switches themes", async () => {
  const app = await open("../App.tsx");
  await measure(app, "2553 PermissionPrompt mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2553 PERMISSIONPROMPT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
