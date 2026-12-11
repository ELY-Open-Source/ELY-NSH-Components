import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2052 CmsArticleList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2052" } });
  await measure(app, "2052 CmsArticleList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2052 CMSARTICLELIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
