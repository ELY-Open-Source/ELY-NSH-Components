import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1593 ConflictWarning: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1593" } });
  await measure(app, "1593 ConflictWarning mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1593 CONFLICTWARNING");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
