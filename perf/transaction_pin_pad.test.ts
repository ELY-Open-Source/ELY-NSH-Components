import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0578 TransactionPinPad: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0578" } });
  await measure(app, "0578 TransactionPinPad mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0578 TRANSACTIONPINPAD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
