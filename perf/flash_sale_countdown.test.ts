import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0665 FlashSaleCountdown: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0665" } });
  await measure(app, "0665 FlashSaleCountdown mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0665 FLASHSALECOUNTDOWN");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
