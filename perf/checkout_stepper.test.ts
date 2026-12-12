import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0633 CheckoutStepper: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0633" } });
  await measure(app, "0633 CheckoutStepper theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
