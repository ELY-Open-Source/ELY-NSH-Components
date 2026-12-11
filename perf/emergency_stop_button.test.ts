import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2200 EmergencyStopButton: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2200" } });
  await measure(app, "2200 EmergencyStopButton mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2200 EMERGENCYSTOPBUTTON");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
