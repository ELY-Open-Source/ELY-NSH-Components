import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1883 FollowButton: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1883" } });
  await measure(app, "1883 FollowButton mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1883 FOLLOWBUTTON");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
