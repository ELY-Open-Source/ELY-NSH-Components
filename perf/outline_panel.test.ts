import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1258 OutlinePanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1258" } });
  await measure(app, "1258 OutlinePanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1258 OUTLINEPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
