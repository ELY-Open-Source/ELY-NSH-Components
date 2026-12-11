import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0469 MarketDataAgreement: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0469" } });
  await measure(app, "0469 MarketDataAgreement mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0469 MARKETDATAAGREEMENT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
