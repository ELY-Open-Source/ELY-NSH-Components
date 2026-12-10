import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1856 MessageActionsMenu: mounts and switches themes", async () => {
  const app = await open("../App.tsx");
  await measure(app, "1856 MessageActionsMenu mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1856 MESSAGEACTIONSMENU");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
