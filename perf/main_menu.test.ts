import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2091 MainMenu: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2091" } });
  await measure(app, "2091 MainMenu mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2091 MAINMENU");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
