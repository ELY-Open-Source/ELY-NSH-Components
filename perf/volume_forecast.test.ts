import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0811 VolumeForecast: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0811" } });
  await measure(app, "0811 VolumeForecast mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0811 VOLUMEFORECAST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
