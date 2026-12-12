import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1168 ReviewComment: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1168" } });
  await measure(app, "1168 ReviewComment theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
