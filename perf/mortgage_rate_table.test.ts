import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0560 MortgageRateTable: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0560" } });
  await measure(app, "0560 MortgageRateTable theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
