import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0414 CurrencyExposure: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0414" } });
  await measure(app, "0414 CurrencyExposure theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
