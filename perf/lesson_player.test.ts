import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0934 LessonPlayer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0934" } });
  await measure(app, "0934 LessonPlayer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0934 LESSONPLAYER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
