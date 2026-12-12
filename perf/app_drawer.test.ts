import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1671 AppDrawer: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1671" } });
  await measure(app, "1671 AppDrawer theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
