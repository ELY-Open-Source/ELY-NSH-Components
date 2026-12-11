import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1929 ScreenShareTile: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1929" } });
  await measure(app, "1929 ScreenShareTile mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1929 SCREENSHARETILE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
