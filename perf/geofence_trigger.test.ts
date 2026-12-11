import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1583 GeofenceTrigger: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1583" } });
  await measure(app, "1583 GeofenceTrigger mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1583 GEOFENCETRIGGER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
