import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2067 RightsLicensing: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2067" } });
  await measure(app, "2067 RightsLicensing mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2067 RIGHTSLICENSING");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
