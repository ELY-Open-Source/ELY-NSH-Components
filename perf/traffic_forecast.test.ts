import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2485 TrafficForecast: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2485" } });
  await measure(app, "2485 TrafficForecast mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2485 TRAFFICFORECAST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
