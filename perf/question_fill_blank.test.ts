import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0973 QuestionFillBlank: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0973" } });
  await measure(app, "0973 QuestionFillBlank mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0973 QUESTIONFILLBLANK");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
