import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1548 DoorWindowSensor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1548" } });
  await measure(app, "1548 DoorWindowSensor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1548 DOORWINDOWSENSOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
