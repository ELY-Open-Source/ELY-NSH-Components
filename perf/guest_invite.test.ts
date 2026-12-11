import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1496 GuestInvite: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1496" } });
  await measure(app, "1496 GuestInvite mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1496 GUESTINVITE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
