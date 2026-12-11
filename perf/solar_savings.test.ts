import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2379 SolarSavings: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2379" } });
  await measure(app, "2379 SolarSavings mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2379 SOLARSAVINGS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
