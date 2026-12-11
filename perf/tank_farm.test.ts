import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2405 TankFarm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2405" } });
  await measure(app, "2405 TankFarm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2405 TANKFARM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
