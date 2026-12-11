import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0550 PaymentFailureRetry: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0550" } });
  await measure(app, "0550 PaymentFailureRetry mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0550 PAYMENTFAILURERETRY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
