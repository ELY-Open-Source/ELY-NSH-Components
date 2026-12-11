import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0357 GridLabelStrip: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0357" } });
  await measure(app, "0357 GridLabelStrip mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0357 GRIDLABELSTRIP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
