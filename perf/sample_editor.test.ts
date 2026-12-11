import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1336 SampleEditor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1336" } });
  await measure(app, "1336 SampleEditor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1336 SAMPLEEDITOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
