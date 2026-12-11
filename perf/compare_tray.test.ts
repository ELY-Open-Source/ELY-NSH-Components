import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0626 CompareTray: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0626" } });
  await measure(app, "0626 CompareTray mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0626 COMPARETRAY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
