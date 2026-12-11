import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2206 OeeGauge: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2206" } });
  await measure(app, "2206 OeeGauge mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2206 OEEGAUGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
