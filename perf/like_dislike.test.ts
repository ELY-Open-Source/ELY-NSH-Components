import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1985 LikeDislike: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1985" } });
  await measure(app, "1985 LikeDislike mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1985 LIKEDISLIKE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
