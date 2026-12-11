import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1304 GainStaging: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1304" } });
  await measure(app, "1304 GainStaging mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1304 GAINSTAGING");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
