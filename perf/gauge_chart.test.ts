import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0228 GaugeChart: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0228" } });
  await measure(app, "0228 GaugeChart theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
