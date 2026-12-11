import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0977 QuestionMath: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0977" } });
  await measure(app, "0977 QuestionMath mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0977 QUESTIONMATH");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
