import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2170 SceneHierarchy: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2170" } });
  await measure(app, "2170 SceneHierarchy mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2170 SCENEHIERARCHY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
