import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2327 PowerCurve: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2327" } });
  await measure(app, "2327 PowerCurve mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2327 POWERCURVE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
