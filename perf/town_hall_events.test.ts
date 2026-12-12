import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2525 TownHallEvents: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2525" } });
  await measure(app, "2525 TownHallEvents theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
