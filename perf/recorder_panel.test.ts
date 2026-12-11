import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1330 RecorderPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1330" } });
  await measure(app, "1330 RecorderPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1330 RECORDERPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
