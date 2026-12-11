import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2141 MvpCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2141" } });
  await measure(app, "2141 MvpCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2141 MVPCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
