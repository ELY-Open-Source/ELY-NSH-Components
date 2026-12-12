import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2428 FeedbackRating: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2428" } });
  await measure(app, "2428 FeedbackRating theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
