import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2047 ExclusiveContentBadge: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2047" } });
  await measure(app, "2047 ExclusiveContentBadge mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2047 EXCLUSIVECONTENTBADGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
