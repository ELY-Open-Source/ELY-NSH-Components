import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2443 AirQualityMap: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2443" } });
  await measure(app, "2443 AirQualityMap theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
