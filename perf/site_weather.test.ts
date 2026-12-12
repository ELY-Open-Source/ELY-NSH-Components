import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2335 SiteWeather: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2335" } });
  await measure(app, "2335 SiteWeather theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
