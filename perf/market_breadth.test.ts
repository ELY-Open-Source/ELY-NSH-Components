import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0373 MarketBreadth: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0373" } });
  await measure(app, "0373 MarketBreadth mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0373 MARKETBREADTH");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
