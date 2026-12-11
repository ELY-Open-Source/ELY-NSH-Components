import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2428 FeedbackRating: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2428" } });
  await measure(app, "2428 FeedbackRating mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2428 FEEDBACKRATING");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
