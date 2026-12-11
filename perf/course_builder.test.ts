import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1005 CourseBuilder: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1005" } });
  await measure(app, "1005 CourseBuilder mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1005 COURSEBUILDER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
