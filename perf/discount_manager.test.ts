import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0696 DiscountManager: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0696" } });
  await measure(app, "0696 DiscountManager mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0696 DISCOUNTMANAGER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
