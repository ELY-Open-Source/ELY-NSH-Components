import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1876 TrendingTopics: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1876" } });
  await measure(app, "1876 TrendingTopics mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1876 TRENDINGTOPICS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
