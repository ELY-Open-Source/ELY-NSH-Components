import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1698 CableLockStatus: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1698" } });
  await measure(app, "1698 CableLockStatus mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1698 CABLELOCKSTATUS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
