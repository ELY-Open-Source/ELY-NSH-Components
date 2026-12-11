import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2522 BudgetTransparency: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2522" } });
  await measure(app, "2522 BudgetTransparency mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2522 BUDGETTRANSPARENCY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
