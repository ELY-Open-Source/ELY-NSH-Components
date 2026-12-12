import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2318 SolarFarmLayout: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2318" } });
  await measure(app, "2318 SolarFarmLayout theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
