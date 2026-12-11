import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0830 EducationArticleCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0830" } });
  await measure(app, "0830 EducationArticleCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0830 EDUCATIONARTICLECARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
