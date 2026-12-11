import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1649 RerouteBanner: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1649" } });
  await measure(app, "1649 RerouteBanner mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1649 REROUTEBANNER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
