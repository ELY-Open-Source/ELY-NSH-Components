import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1869 CommentItem: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1869" } });
  await measure(app, "1869 CommentItem mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1869 COMMENTITEM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
