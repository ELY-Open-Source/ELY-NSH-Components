import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1532 GuestAccess: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1532" } });
  await measure(app, "1532 GuestAccess mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1532 GUESTACCESS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
