import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1359 FlangerPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1359" } });
  await measure(app, "1359 FlangerPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1359 FLANGERPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
