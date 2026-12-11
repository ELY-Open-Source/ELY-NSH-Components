import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1896 FollowersList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1896" } });
  await measure(app, "1896 FollowersList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1896 FOLLOWERSLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
