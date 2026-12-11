import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2382 EvChargingSchedule: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2382" } });
  await measure(app, "2382 EvChargingSchedule mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2382 EVCHARGINGSCHEDULE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
