import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0972 QuestionMultiSelect: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0972" } });
  await measure(app, "0972 QuestionMultiSelect mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0972 QUESTIONMULTISELECT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
