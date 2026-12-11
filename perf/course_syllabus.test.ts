import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0933 CourseSyllabus: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0933" } });
  await measure(app, "0933 CourseSyllabus mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0933 COURSESYLLABUS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
