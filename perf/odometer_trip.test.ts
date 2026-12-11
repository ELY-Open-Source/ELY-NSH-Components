import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1626 OdometerTrip: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1626" } });
  await measure(app, "1626 OdometerTrip mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1626 ODOMETERTRIP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
