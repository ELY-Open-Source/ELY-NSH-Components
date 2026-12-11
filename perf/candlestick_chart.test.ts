import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0224 CandlestickChart: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0224" } });
  await measure(app, "0224 CandlestickChart mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0224 CANDLESTICKCHART");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
