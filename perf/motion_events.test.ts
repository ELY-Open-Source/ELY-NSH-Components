import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1541 MotionEvents: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1541" } });
  await measure(app, "1541 MotionEvents mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1541 MOTIONEVENTS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
