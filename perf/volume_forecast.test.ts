import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0811 VolumeForecast: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0811" } });
  await measure(app, "0811 VolumeForecast theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
