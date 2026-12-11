import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1056 InviteAccept: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1056" } });
  await measure(app, "1056 InviteAccept mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1056 INVITEACCEPT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
