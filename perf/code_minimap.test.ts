import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1256 CodeMinimap: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1256" } });
  await measure(app, "1256 CodeMinimap mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1256 CODEMINIMAP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
