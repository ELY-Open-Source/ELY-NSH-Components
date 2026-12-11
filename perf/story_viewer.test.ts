import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1873 StoryViewer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1873" } });
  await measure(app, "1873 StoryViewer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1873 STORYVIEWER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
