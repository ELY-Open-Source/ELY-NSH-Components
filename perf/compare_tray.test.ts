import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0626 CompareTray: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0626" } });
  await measure(app, "0626 CompareTray theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
