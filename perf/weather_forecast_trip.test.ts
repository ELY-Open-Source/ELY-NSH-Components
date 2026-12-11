import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1832 WeatherForecastTrip: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1832" } });
  await measure(app, "1832 WeatherForecastTrip mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1832 WEATHERFORECASTTRIP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
