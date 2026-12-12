import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0478 TransactionDetail: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0478" } });
  await measure(app, "0478 TransactionDetail theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
