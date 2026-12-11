import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2400 PressureProfile: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2400" } });
  await measure(app, "2400 PressureProfile mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2400 PRESSUREPROFILE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
