import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0974 QuestionMatching: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0974" } });
  await measure(app, "0974 QuestionMatching theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
