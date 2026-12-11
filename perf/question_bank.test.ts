import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0992 QuestionBank: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0992" } });
  await measure(app, "0992 QuestionBank mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0992 QUESTIONBANK");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
