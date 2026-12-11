import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1778 VehicleCheckPhotos: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1778" } });
  await measure(app, "1778 VehicleCheckPhotos mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1778 VEHICLECHECKPHOTOS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
