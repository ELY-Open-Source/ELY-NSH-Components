import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0139 SurveyQuestion: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0139" } });
  await measure(app, "0139 SurveyQuestion mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0139 SURVEYQUESTION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
