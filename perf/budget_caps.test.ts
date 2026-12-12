import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2623 BudgetCaps: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2623" } });
  await measure(app, "2623 BudgetCaps theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
