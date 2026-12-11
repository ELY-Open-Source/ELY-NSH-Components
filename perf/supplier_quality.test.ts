import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2253 SupplierQuality: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2253" } });
  await measure(app, "2253 SupplierQuality mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2253 SUPPLIERQUALITY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
