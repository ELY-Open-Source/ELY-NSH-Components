import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1662 GameLauncher: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1662" } });
  await measure(app, "1662 GameLauncher mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1662 GAMELAUNCHER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
