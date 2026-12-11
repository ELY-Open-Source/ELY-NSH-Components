import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0261 CurveEditor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0261" } });
  await measure(app, "0261 CurveEditor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0261 CURVEEDITOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
