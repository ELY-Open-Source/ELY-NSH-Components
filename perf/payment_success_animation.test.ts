import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0549 PaymentSuccessAnimation: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0549" } });
  await measure(app, "0549 PaymentSuccessAnimation theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
