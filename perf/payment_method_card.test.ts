import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1108 PaymentMethodCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1108" } });
  await measure(app, "1108 PaymentMethodCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1108 PAYMENTMETHODCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
