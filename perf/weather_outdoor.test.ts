import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1571 WeatherOutdoor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1571" } });
  await measure(app, "1571 WeatherOutdoor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1571 WEATHEROUTDOOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
