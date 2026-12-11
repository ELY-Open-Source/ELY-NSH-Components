import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2339 CellTemperatureMap: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2339" } });
  await measure(app, "2339 CellTemperatureMap mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2339 CELLTEMPERATUREMAP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
