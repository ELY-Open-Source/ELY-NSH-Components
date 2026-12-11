import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2151 PurchaseConfirm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2151" } });
  await measure(app, "2151 PurchaseConfirm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2151 PURCHASECONFIRM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
