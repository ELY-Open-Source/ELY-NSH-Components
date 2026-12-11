import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0378 MarketStatusBadge: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0378" } });
  await measure(app, "0378 MarketStatusBadge mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0378 MARKETSTATUSBADGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
