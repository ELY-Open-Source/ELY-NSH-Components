import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2453 ResourceDeployment: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2453" } });
  await measure(app, "2453 ResourceDeployment mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2453 RESOURCEDEPLOYMENT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
