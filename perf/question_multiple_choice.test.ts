import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0971 QuestionMultipleChoice: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0971" } });
  await measure(app, "0971 QuestionMultipleChoice mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0971 QUESTIONMULTIPLECHOICE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
