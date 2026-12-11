import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0118 StepIndicator: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0118" } });
  await measure(app, "0118 StepIndicator mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0118 STEPINDICATOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
