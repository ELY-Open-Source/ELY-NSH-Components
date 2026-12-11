import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0632 CouponInput: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0632" } });
  await measure(app, "0632 CouponInput mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0632 COUPONINPUT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
