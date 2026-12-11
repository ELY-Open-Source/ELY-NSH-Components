import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2440 IotSensorMap: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2440" } });
  await measure(app, "2440 IotSensorMap mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2440 IOTSENSORMAP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
