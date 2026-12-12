import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0378 MarketStatusBadge: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0378" } });
  await measure(app, "0378 MarketStatusBadge theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
