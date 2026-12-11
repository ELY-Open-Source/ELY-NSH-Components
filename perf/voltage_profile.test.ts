import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2304 VoltageProfile: mounts and switches themes", async () => {
  const app = await open("../App.tsx");
  await measure(app, "2304 VoltageProfile mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2304 VOLTAGEPROFILE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
