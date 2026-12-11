import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2508 WaterSupplyStatus: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2508" } });
  await measure(app, "2508 WaterSupplyStatus mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2508 WATERSUPPLYSTATUS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
