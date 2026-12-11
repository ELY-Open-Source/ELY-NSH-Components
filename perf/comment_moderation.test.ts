import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2026 CommentModeration: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2026" } });
  await measure(app, "2026 CommentModeration mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2026 COMMENTMODERATION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
