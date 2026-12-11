import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0435 SentimentGauge: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0435" } });
  await measure(app, "0435 SentimentGauge mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0435 SENTIMENTGAUGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
