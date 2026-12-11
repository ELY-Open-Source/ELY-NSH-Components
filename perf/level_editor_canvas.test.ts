import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2166 LevelEditorCanvas: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2166" } });
  await measure(app, "2166 LevelEditorCanvas mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2166 LEVELEDITORCANVAS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
