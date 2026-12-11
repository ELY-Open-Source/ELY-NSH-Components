import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1289 GroupTrack: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1289" } });
  await measure(app, "1289 GroupTrack mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1289 GROUPTRACK");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
