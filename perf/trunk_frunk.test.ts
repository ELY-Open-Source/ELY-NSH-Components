import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1680 TrunkFrunk: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1680" } });
  await measure(app, "1680 TrunkFrunk mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1680 TRUNKFRUNK");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
