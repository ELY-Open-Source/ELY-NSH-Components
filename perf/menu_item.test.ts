import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0115 MenuItem: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0115" } });
  await measure(app, "0115 MenuItem mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0115 MENUITEM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
