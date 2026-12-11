import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0170 DropdownMenu: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0170" } });
  await measure(app, "0170 DropdownMenu mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0170 DROPDOWNMENU");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
