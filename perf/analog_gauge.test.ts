import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0324 AnalogGauge: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0324" } });
  await measure(app, "0324 AnalogGauge mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0324 ANALOGGAUGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
