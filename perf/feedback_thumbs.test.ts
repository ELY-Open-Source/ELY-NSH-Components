import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2538 FeedbackThumbs: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2538" } });
  await measure(app, "2538 FeedbackThumbs mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2538 FEEDBACKTHUMBS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
