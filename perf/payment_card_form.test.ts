import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0130 PaymentCardForm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0130" } });
  await measure(app, "0130 PaymentCardForm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0130 PAYMENTCARDFORM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
