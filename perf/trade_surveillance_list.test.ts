import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0446 TradeSurveillanceList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0446" } });
  await measure(app, "0446 TradeSurveillanceList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0446 TRADESURVEILLANCELIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
