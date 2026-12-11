import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2442 WeatherRadar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2442" } });
  await measure(app, "2442 WeatherRadar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2442 WEATHERRADAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
