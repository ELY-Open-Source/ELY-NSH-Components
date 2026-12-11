import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0278 InviteDialog: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0278" } });
  await measure(app, "0278 InviteDialog mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0278 INVITEDIALOG");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
