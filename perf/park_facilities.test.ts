import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2513 ParkFacilities: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2513" } });
  await measure(app, "2513 ParkFacilities mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2513 PARKFACILITIES");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
