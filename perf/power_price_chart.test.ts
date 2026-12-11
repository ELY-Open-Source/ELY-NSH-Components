import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2356 PowerPriceChart: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2356" } });
  await measure(app, "2356 PowerPriceChart mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2356 POWERPRICECHART");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
