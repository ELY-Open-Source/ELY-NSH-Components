import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2518 HousingApplication: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2518" } });
  await measure(app, "2518 HousingApplication mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2518 HOUSINGAPPLICATION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
