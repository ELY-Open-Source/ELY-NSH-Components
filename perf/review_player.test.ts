import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1463 ReviewPlayer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1463" } });
  await measure(app, "1463 ReviewPlayer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1463 REVIEWPLAYER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
