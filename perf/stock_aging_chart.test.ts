import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0751 StockAgingChart: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0751" } });
  await measure(app, "0751 StockAgingChart mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0751 STOCKAGINGCHART");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
