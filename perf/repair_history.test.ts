import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2220 RepairHistory: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2220" } });
  await measure(app, "2220 RepairHistory mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2220 REPAIRHISTORY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
