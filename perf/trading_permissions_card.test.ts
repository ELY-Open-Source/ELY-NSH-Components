import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0465 TradingPermissionsCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0465" } });
  await measure(app, "0465 TradingPermissionsCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0465 TRADINGPERMISSIONSCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
