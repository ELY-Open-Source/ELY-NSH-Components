import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1106 DowngradeFlow: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1106" } });
  await measure(app, "1106 DowngradeFlow mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1106 DOWNGRADEFLOW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
