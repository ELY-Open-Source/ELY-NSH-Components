import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1617 GearIndicator: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1617" } });
  await measure(app, "1617 GearIndicator mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1617 GEARINDICATOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
