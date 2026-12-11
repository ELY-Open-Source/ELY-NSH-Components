import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0333 Keyboard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0333" } });
  await measure(app, "0333 Keyboard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0333 KEYBOARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
