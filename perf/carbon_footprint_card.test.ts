import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0810 CarbonFootprintCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0810" } });
  await measure(app, "0810 CarbonFootprintCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0810 CARBONFOOTPRINTCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
