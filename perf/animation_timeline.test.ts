import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2169 AnimationTimeline: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2169" } });
  await measure(app, "2169 AnimationTimeline theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
