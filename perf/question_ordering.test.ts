import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0975 QuestionOrdering: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0975" } });
  await measure(app, "0975 QuestionOrdering mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0975 QUESTIONORDERING");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
