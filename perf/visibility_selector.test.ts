import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2019 VisibilitySelector: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2019" } });
  await measure(app, "2019 VisibilitySelector mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2019 VISIBILITYSELECTOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
