import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1395 TransitionPicker: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1395" } });
  await measure(app, "1395 TransitionPicker mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1395 TRANSITIONPICKER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
