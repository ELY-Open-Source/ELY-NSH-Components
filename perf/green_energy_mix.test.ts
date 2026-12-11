import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2392 GreenEnergyMix: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2392" } });
  await measure(app, "2392 GreenEnergyMix mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2392 GREENENERGYMIX");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
