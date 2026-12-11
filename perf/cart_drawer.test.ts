import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0627 CartDrawer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0627" } });
  await measure(app, "0627 CartDrawer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0627 CARTDRAWER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
