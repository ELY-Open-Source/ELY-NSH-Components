import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1897 FriendRequests: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1897" } });
  await measure(app, "1897 FriendRequests mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1897 FRIENDREQUESTS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
