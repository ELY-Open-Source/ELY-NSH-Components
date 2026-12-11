import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1324 VelocityCurve: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1324" } });
  await measure(app, "1324 VelocityCurve mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1324 VELOCITYCURVE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
