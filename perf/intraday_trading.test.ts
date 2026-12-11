import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2358 IntradayTrading: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2358" } });
  await measure(app, "2358 IntradayTrading mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2358 INTRADAYTRADING");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
