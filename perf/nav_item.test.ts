import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0114 NavItem: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0114" } });
  await measure(app, "0114 NavItem mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0114 NAVITEM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
