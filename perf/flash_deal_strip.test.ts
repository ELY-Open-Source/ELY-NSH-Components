import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0682 FlashDealStrip: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0682" } });
  await measure(app, "0682 FlashDealStrip mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0682 FLASHDEALSTRIP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
