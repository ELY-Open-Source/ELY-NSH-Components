import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0304 DualKnob: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0304" } });
  await measure(app, "0304 DualKnob mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0304 DUALKNOB");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
