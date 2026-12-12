import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1571 WeatherOutdoor: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1571" } });
  await measure(app, "1571 WeatherOutdoor theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
