import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1084 InviteMembersDialog: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1084" } });
  await measure(app, "1084 InviteMembersDialog mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1084 INVITEMEMBERSDIALOG");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
