import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1466 CommentThreadTimeline: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1466" } });
  await measure(app, "1466 CommentThreadTimeline mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1466 COMMENTTHREADTIMELINE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
