import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1341 PitchShift: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1341" } });
  await measure(app, "1341 PitchShift theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
