import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1640 SpeedLimitSign: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1640" } });
  await measure(app, "1640 SpeedLimitSign mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1640 SPEEDLIMITSIGN");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
