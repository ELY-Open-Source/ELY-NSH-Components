import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2149 CurrencyBalance: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2149" } });
  await measure(app, "2149 CurrencyBalance theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
