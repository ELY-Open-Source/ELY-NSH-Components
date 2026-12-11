import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0978 ExamTimer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0978" } });
  await measure(app, "0978 ExamTimer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0978 EXAMTIMER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
