import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0421 EarningsSurpriseChart: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0421" } });
  await measure(app, "0421 EarningsSurpriseChart theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
