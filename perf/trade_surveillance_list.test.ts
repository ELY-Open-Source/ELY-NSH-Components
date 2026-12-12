import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0446 TradeSurveillanceList: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0446" } });
  await measure(app, "0446 TradeSurveillanceList theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
