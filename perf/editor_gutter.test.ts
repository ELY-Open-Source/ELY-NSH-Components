import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1255 EditorGutter: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1255" } });
  await measure(app, "1255 EditorGutter mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1255 EDITORGUTTER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
