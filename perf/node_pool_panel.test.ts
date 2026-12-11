import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1240 NodePoolPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1240" } });
  await measure(app, "1240 NodePoolPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1240 NODEPOOLPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
