import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1062 PlanPickerOnboarding: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1062" } });
  await measure(app, "1062 PlanPickerOnboarding mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1062 PLANPICKERONBOARDING");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
