import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2549 PlanChecklist: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2549" } });
  await measure(app, "2549 PlanChecklist mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2549 PLANCHECKLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
