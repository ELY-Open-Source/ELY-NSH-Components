import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1105 UpgradeDialog: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1105" } });
  await measure(app, "1105 UpgradeDialog mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1105 UPGRADEDIALOG");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
