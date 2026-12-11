import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2250 FirstArticle: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2250" } });
  await measure(app, "2250 FirstArticle mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2250 FIRSTARTICLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
