import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2258 ControlPlan: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2258" } });
  await measure(app, "2258 ControlPlan theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
