import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1836 EmergencyInfo: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1836" } });
  await measure(app, "1836 EmergencyInfo mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1836 EMERGENCYINFO");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
