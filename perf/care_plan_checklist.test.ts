import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0829 CarePlanChecklist: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0829" } });
  await measure(app, "0829 CarePlanChecklist mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0829 CAREPLANCHECKLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
