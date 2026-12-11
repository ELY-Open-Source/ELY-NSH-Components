import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0532 CheckoutPaymentSheet: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0532" } });
  await measure(app, "0532 CheckoutPaymentSheet mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0532 CHECKOUTPAYMENTSHEET");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
