import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1820 ElevationProfile: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1820" } });
  await measure(app, "1820 ElevationProfile mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1820 ELEVATIONPROFILE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
