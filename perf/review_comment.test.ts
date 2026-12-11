import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1168 ReviewComment: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1168" } });
  await measure(app, "1168 ReviewComment mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1168 REVIEWCOMMENT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
