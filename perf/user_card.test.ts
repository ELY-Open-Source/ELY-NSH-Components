import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0282 UserCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0282" } });
  await measure(app, "0282 UserCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0282 USERCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
