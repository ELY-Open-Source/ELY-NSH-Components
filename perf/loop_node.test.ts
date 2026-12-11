import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2608 LoopNode: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2608" } });
  await measure(app, "2608 LoopNode mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2608 LOOPNODE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
