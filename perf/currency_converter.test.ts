import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1830 CurrencyConverter: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1830" } });
  await measure(app, "1830 CurrencyConverter mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1830 CURRENCYCONVERTER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
