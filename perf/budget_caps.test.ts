import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2623 BudgetCaps: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2623" } });
  await measure(app, "2623 BudgetCaps mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2623 BUDGETCAPS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
