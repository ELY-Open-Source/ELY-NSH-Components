import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1419 MotionPresets: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1419" } });
  await measure(app, "1419 MotionPresets mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1419 MOTIONPRESETS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
