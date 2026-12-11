import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1282 LoopRegion: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1282" } });
  await measure(app, "1282 LoopRegion mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1282 LOOPREGION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
