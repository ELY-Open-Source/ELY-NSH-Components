import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0331 StepSequencer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0331" } });
  await measure(app, "0331 StepSequencer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0331 STEPSEQUENCER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
