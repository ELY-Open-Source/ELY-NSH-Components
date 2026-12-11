import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1841 TripStats: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1841" } });
  await measure(app, "1841 TripStats mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1841 TRIPSTATS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
