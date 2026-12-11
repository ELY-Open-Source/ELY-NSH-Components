import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2433 DistrictMap: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2433" } });
  await measure(app, "2433 DistrictMap mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2433 DISTRICTMAP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
