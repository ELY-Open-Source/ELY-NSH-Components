import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0679 BadgeRibbon: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0679" } });
  await measure(app, "0679 BadgeRibbon mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0679 BADGERIBBON");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
