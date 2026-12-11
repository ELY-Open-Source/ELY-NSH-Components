import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0835 SurveyPrompt: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0835" } });
  await measure(app, "0835 SurveyPrompt mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0835 SURVEYPROMPT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
