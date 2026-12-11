import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2389 PaymentHistoryEnergy: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2389" } });
  await measure(app, "2389 PaymentHistoryEnergy mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2389 PAYMENTHISTORYENERGY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
