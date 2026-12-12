import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2423 FeePayment: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2423" } });
  await measure(app, "2423 FeePayment theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
