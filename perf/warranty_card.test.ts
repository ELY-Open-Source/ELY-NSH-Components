import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0660 WarrantyCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0660" } });
  await measure(app, "0660 WarrantyCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0660 WARRANTYCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
