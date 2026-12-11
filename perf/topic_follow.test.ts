import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1974 TopicFollow: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1974" } });
  await measure(app, "1974 TopicFollow mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1974 TOPICFOLLOW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
