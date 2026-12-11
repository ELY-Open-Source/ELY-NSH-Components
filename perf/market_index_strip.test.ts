import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0364 MarketIndexStrip: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0364" } });
  await measure(app, "0364 MarketIndexStrip mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0364 MARKETINDEXSTRIP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
