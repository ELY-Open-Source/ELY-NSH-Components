import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2303 FrequencyGauge: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2303" } });
  await measure(app, "2303 FrequencyGauge mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2303 FREQUENCYGAUGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
