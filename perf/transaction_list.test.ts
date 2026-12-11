import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0477 TransactionList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0477" } });
  await measure(app, "0477 TransactionList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0477 TRANSACTIONLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
