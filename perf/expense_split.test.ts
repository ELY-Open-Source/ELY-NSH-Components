import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1829 ExpenseSplit: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1829" } });
  await measure(app, "1829 ExpenseSplit mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1829 EXPENSESPLIT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
