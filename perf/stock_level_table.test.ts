import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0741 StockLevelTable: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0741" } });
  await measure(app, "0741 StockLevelTable mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0741 STOCKLEVELTABLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
