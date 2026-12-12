import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0430 StockScreener: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0430" } });
  await measure(app, "0430 StockScreener theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
