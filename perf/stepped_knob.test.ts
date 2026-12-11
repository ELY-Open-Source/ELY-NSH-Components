import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0303 SteppedKnob: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0303" } });
  await measure(app, "0303 SteppedKnob mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0303 STEPPEDKNOB");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
