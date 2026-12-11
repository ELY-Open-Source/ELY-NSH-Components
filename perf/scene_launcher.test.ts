import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1287 SceneLauncher: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1287" } });
  await measure(app, "1287 SceneLauncher mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1287 SCENELAUNCHER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
