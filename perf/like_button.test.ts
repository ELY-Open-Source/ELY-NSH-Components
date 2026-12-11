import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1870 LikeButton: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1870" } });
  await measure(app, "1870 LikeButton mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1870 LIKEBUTTON");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
