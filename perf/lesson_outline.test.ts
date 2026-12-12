import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0935 LessonOutline: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0935" } });
  await measure(app, "0935 LessonOutline theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
