import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1582 SunriseSunset: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1582" } });
  await measure(app, "1582 SunriseSunset mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1582 SUNRISESUNSET");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
