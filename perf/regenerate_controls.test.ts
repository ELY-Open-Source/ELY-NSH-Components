import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2537 RegenerateControls: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2537" } });
  await measure(app, "2537 RegenerateControls mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2537 REGENERATECONTROLS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
