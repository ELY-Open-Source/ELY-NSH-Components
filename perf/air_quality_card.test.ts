import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1565 AirQualityCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1565" } });
  await measure(app, "1565 AirQualityCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1565 AIRQUALITYCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
