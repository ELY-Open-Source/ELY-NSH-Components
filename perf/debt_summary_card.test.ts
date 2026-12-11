import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0563 DebtSummaryCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0563" } });
  await measure(app, "0563 DebtSummaryCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0563 DEBTSUMMARYCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
