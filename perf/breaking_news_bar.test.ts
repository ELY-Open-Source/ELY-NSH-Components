import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1965 BreakingNewsBar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1965" } });
  await measure(app, "1965 BreakingNewsBar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1965 BREAKINGNEWSBAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
