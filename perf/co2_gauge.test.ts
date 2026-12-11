import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1566 Co2Gauge: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1566" } });
  await measure(app, "1566 Co2Gauge mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1566 CO2GAUGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
