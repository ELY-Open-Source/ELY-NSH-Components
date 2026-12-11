import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2013 PlayCountBadge: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2013" } });
  await measure(app, "2013 PlayCountBadge mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2013 PLAYCOUNTBADGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
