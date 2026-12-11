import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2285 EmissionsMonitor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2285" } });
  await measure(app, "2285 EmissionsMonitor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2285 EMISSIONSMONITOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
