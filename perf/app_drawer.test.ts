import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1671 AppDrawer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1671" } });
  await measure(app, "1671 AppDrawer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1671 APPDRAWER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
