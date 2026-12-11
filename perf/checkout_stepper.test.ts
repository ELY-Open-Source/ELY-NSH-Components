import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0633 CheckoutStepper: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0633" } });
  await measure(app, "0633 CheckoutStepper mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0633 CHECKOUTSTEPPER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
