import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0786 CashOnDeliveryPanel: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0786" } });
  await measure(app, "0786 CashOnDeliveryPanel theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
