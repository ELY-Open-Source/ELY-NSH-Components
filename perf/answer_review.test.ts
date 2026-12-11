import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0981 AnswerReview: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0981" } });
  await measure(app, "0981 AnswerReview mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0981 ANSWERREVIEW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
