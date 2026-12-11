import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1115 PromoCodeRedeem: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1115" } });
  await measure(app, "1115 PromoCodeRedeem mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1115 PROMOCODEREDEEM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
