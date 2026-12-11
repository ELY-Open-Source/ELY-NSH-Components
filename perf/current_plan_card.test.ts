import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1104 CurrentPlanCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1104" } });
  await measure(app, "1104 CurrentPlanCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1104 CURRENTPLANCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
