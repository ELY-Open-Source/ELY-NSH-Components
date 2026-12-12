import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0533 PaymentMethodList: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0533" } });
  await measure(app, "0533 PaymentMethodList theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
