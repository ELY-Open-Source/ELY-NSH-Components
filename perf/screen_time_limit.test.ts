import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1948 ScreenTimeLimit: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1948" } });
  await measure(app, "1948 ScreenTimeLimit mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1948 SCREENTIMELIMIT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
