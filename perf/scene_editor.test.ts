import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1527 SceneEditor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1527" } });
  await measure(app, "1527 SceneEditor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1527 SCENEEDITOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
