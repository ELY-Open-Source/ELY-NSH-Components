import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1645 ParkingFinder: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1645" } });
  await measure(app, "1645 ParkingFinder mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1645 PARKINGFINDER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
