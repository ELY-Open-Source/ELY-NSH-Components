import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0984 AutoGradeResult: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0984" } });
  await measure(app, "0984 AutoGradeResult mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0984 AUTOGRADERESULT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
