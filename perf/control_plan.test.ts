import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2258 ControlPlan: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2258" } });
  await measure(app, "2258 ControlPlan mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2258 CONTROLPLAN");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
