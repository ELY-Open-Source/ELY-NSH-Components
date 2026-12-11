import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1388 VideoTrack: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1388" } });
  await measure(app, "1388 VideoTrack mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1388 VIDEOTRACK");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
