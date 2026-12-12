import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0426 NewsFeedPanel: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0426" } });
  await measure(app, "0426 NewsFeedPanel theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
