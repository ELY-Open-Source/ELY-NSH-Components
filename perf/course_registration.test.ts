import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1012 CourseRegistration: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1012" } });
  await measure(app, "1012 CourseRegistration mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1012 COURSEREGISTRATION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
