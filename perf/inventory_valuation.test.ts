import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0758 InventoryValuation: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0758" } });
  await measure(app, "0758 InventoryValuation mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0758 INVENTORYVALUATION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
