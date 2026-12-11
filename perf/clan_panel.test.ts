import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2145 ClanPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2145" } });
  await measure(app, "2145 ClanPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2145 CLANPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
