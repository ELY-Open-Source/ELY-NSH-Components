import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1143 FeedbackWidget: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1143" } });
  await measure(app, "1143 FeedbackWidget mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1143 FEEDBACKWIDGET");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
