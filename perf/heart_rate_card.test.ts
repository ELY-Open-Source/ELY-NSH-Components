import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0912 HeartRateCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0912" } });
  await measure(app, "0912 HeartRateCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0912 HEARTRATECARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
