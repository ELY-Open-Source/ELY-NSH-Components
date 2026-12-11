import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0555 CreditScoreGauge: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0555" } });
  await measure(app, "0555 CreditScoreGauge mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0555 CREDITSCOREGAUGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
