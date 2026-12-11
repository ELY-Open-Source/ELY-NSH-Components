import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0180 HamburgerMenu: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0180" } });
  await measure(app, "0180 HamburgerMenu mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0180 HAMBURGERMENU");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
