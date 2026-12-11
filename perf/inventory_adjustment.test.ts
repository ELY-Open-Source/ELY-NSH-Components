import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0749 InventoryAdjustment: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0749" } });
  await measure(app, "0749 InventoryAdjustment mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0749 INVENTORYADJUSTMENT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
