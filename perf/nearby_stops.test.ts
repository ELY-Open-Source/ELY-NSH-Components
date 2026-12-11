import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1762 NearbyStops: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1762" } });
  await measure(app, "1762 NearbyStops mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1762 NEARBYSTOPS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
