import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2098 ControlsRebind: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2098" } });
  await measure(app, "2098 ControlsRebind mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2098 CONTROLSREBIND");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
