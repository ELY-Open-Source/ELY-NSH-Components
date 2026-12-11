import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0566 RateComparisonTable: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0566" } });
  await measure(app, "0566 RateComparisonTable mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0566 RATECOMPARISONTABLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
