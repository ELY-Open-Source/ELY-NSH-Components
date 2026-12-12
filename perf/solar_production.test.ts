import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1561 SolarProduction: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1561" } });
  await measure(app, "1561 SolarProduction theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
