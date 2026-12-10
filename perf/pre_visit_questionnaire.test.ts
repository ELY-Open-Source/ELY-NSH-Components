import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0846 PreVisitQuestionnaire: mounts and switches themes", async () => {
  const app = await open("../App.tsx");
  await measure(app, "0846 PreVisitQuestionnaire mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0846 PREVISITQUESTIONNAIRE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
