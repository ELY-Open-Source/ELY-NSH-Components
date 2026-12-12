import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0846 PreVisitQuestionnaire: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0846" } });
  await measure(app, "0846 PreVisitQuestionnaire theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
