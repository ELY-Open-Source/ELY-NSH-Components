import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1556 EmergencyCall: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1556" } });
  await measure(app, "1556 EmergencyCall mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1556 EMERGENCYCALL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
