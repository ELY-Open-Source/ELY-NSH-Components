import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1531 NightModeToggle: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1531" } });
  await measure(app, "1531 NightModeToggle mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1531 NIGHTMODETOGGLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
