import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1357 ChorusPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1357" } });
  await measure(app, "1357 ChorusPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1357 CHORUSPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
