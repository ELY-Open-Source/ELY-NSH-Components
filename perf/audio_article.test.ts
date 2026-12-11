import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1970 AudioArticle: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1970" } });
  await measure(app, "1970 AudioArticle mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1970 AUDIOARTICLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
