import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1783 PassPlans: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1783" } });
  await measure(app, "1783 PassPlans mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1783 PASSPLANS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
