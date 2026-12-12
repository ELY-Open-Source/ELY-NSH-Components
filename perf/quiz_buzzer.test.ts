import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0954 QuizBuzzer: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0954" } });
  await measure(app, "0954 QuizBuzzer theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
