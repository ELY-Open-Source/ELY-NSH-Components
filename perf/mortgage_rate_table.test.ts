import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0560 MortgageRateTable: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0560" } });
  await measure(app, "0560 MortgageRateTable mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0560 MORTGAGERATETABLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
