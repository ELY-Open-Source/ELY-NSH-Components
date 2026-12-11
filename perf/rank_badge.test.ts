import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2142 RankBadge: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2142" } });
  await measure(app, "2142 RankBadge mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2142 RANKBADGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
