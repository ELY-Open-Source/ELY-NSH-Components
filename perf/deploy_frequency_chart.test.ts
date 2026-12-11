import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1196 DeployFrequencyChart: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1196" } });
  await measure(app, "1196 DeployFrequencyChart mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1196 DEPLOYFREQUENCYCHART");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
