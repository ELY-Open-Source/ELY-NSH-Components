import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2130 FriendsListGame: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2130" } });
  await measure(app, "2130 FriendsListGame mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2130 FRIENDSLISTGAME");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
