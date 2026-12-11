import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0416 DrawdownChart: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0416" } });
  await measure(app, "0416 DrawdownChart mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0416 DRAWDOWNCHART");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
