import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0483 SavingsGoalCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0483" } });
  await measure(app, "0483 SavingsGoalCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0483 SAVINGSGOALCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
