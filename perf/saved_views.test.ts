import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1076 SavedViews: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1076" } });
  await measure(app, "1076 SavedViews mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1076 SAVEDVIEWS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
