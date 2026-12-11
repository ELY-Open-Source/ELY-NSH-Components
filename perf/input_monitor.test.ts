import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1332 InputMonitor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1332" } });
  await measure(app, "1332 InputMonitor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1332 INPUTMONITOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
