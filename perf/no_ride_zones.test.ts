import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1774 NoRideZones: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1774" } });
  await measure(app, "1774 NoRideZones mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1774 NORIDEZONES");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
