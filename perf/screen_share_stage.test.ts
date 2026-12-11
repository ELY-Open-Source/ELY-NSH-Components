import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0959 ScreenShareStage: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0959" } });
  await measure(app, "0959 ScreenShareStage mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0959 SCREENSHARESTAGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
