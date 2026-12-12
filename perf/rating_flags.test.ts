import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1433 RatingFlags: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1433" } });
  await measure(app, "1433 RatingFlags theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
