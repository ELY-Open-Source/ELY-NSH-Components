import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2335 SiteWeather: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2335" } });
  await measure(app, "2335 SiteWeather mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2335 SITEWEATHER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
