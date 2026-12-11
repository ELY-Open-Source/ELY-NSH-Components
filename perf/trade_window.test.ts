import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2161 TradeWindow: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2161" } });
  await measure(app, "2161 TradeWindow mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2161 TRADEWINDOW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
