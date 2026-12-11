import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2451 EmergencyCommand: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2451" } });
  await measure(app, "2451 EmergencyCommand mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2451 EMERGENCYCOMMAND");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
