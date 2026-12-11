import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0619 TrendingTags: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0619" } });
  await measure(app, "0619 TrendingTags mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0619 TRENDINGTAGS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
