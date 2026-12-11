import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1433 RatingFlags: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1433" } });
  await measure(app, "1433 RatingFlags mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1433 RATINGFLAGS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
