import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0736 CrossDockBoard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0736" } });
  await measure(app, "0736 CrossDockBoard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0736 CROSSDOCKBOARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
