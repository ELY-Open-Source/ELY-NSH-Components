import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0595 StockIndicator: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0595" } });
  await measure(app, "0595 StockIndicator mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0595 STOCKINDICATOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
