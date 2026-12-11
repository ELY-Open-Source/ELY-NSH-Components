import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0931 CourseCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0931" } });
  await measure(app, "0931 CourseCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0931 COURSECARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
