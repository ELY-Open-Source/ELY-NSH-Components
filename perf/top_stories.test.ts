import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1964 TopStories: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1964" } });
  await measure(app, "1964 TopStories theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
