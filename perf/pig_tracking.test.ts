import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2404 PigTracking: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2404" } });
  await measure(app, "2404 PigTracking mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2404 PIGTRACKING");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
