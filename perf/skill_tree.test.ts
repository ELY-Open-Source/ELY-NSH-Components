import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1027 SkillTree: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1027" } });
  await measure(app, "1027 SkillTree theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
