import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2109 InventoryGrid: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2109" } });
  await measure(app, "2109 InventoryGrid mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2109 INVENTORYGRID");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
