import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2333 YawPitchStatus: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2333" } });
  await measure(app, "2333 YawPitchStatus mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2333 YAWPITCHSTATUS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
