import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2302 LoadForecast: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2302" } });
  await measure(app, "2302 LoadForecast mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2302 LOADFORECAST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
