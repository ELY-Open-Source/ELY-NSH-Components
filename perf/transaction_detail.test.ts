import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0478 TransactionDetail: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0478" } });
  await measure(app, "0478 TransactionDetail mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0478 TRANSACTIONDETAIL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
