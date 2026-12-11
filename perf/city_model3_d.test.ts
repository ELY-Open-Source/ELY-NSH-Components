import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2447 CityModel3D: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2447" } });
  await measure(app, "2447 CityModel3D mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2447 CITYMODEL3D");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
