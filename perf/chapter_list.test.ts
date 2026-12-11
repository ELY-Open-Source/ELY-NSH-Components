import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2006 ChapterList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2006" } });
  await measure(app, "2006 ChapterList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2006 CHAPTERLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
