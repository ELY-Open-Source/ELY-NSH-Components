import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2067 RightsLicensing: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2067" } });
  await measure(app, "2067 RightsLicensing theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
