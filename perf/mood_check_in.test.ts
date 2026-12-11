import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0923 MoodCheckIn: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0923" } });
  await measure(app, "0923 MoodCheckIn mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0923 MOODCHECKIN");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
