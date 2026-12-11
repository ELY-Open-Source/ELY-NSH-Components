import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1552 ActivityZones: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1552" } });
  await measure(app, "1552 ActivityZones mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1552 ACTIVITYZONES");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
