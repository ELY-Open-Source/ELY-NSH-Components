import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0291 KeyboardShortcutHelp: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0291" } });
  await measure(app, "0291 KeyboardShortcutHelp mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0291 KEYBOARDSHORTCUTHELP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
