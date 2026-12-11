import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2150 CurrencyPacks: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2150" } });
  await measure(app, "2150 CurrencyPacks mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2150 CURRENCYPACKS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
