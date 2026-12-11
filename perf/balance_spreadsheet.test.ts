import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2176 BalanceSpreadsheet: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2176" } });
  await measure(app, "2176 BalanceSpreadsheet mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2176 BALANCESPREADSHEET");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
