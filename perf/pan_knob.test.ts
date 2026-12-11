import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1294 PanKnob: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1294" } });
  await measure(app, "1294 PanKnob mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1294 PANKNOB");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
