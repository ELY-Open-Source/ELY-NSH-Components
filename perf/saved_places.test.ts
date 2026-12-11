import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1815 SavedPlaces: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1815" } });
  await measure(app, "1815 SavedPlaces mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1815 SAVEDPLACES");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
