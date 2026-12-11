import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0979 ExamNavigator: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0979" } });
  await measure(app, "0979 ExamNavigator mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0979 EXAMNAVIGATOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
