import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0993 ExamBuilder: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0993" } });
  await measure(app, "0993 ExamBuilder mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0993 EXAMBUILDER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
