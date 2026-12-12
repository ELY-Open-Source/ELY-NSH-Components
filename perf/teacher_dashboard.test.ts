import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0988 TeacherDashboard: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0988" } });
  await measure(app, "0988 TeacherDashboard theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
