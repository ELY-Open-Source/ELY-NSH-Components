import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0755 StockMovementLog: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0755" } });
  await measure(app, "0755 StockMovementLog mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0755 STOCKMOVEMENTLOG");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
