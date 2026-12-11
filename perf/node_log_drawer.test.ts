import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2613 NodeLogDrawer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2613" } });
  await measure(app, "2613 NodeLogDrawer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2613 NODELOGDRAWER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
