import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0274 CommentThread: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0274" } });
  await measure(app, "0274 CommentThread mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0274 COMMENTTHREAD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
