import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1345 ResampleButton: mounts and switches themes", async () => {
  const app = await open("../App.tsx");
  await measure(app, "1345 ResampleButton mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1345 RESAMPLEBUTTON");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
