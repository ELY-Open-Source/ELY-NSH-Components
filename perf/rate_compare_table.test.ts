import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0716 RateCompareTable: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0716" } });
  await measure(app, "0716 RateCompareTable mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0716 RATECOMPARETABLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
