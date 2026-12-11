import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2426 PolicyArticle: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2426" } });
  await measure(app, "2426 PolicyArticle mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2426 POLICYARTICLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
