import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1888 MutualFriends: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1888" } });
  await measure(app, "1888 MutualFriends mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1888 MUTUALFRIENDS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
