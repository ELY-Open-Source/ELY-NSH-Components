import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2190 MotorStatus: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2190" } });
  await measure(app, "2190 MotorStatus mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2190 MOTORSTATUS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
