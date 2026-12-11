import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0963 WordCloud: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0963" } });
  await measure(app, "0963 WordCloud mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0963 WORDCLOUD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
