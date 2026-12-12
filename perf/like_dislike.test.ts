import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1985 LikeDislike: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1985" } });
  await measure(app, "1985 LikeDislike theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
