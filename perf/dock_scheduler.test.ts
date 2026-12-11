import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0735 DockScheduler: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0735" } });
  await measure(app, "0735 DockScheduler mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0735 DOCKSCHEDULER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
