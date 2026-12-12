import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0477 TransactionList: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0477" } });
  await measure(app, "0477 TransactionList theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
