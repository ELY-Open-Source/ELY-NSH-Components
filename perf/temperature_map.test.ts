import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1568 TemperatureMap: mounts and switches themes", async () => {
  const app = await open("../App.tsx");
  await measure(app, "1568 TemperatureMap mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1568 TEMPERATUREMAP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
