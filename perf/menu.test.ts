import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0167 Menu: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0167" } });
  await measure(app, "0167 Menu mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0167 MENU");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
