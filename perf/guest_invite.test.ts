import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1496 GuestInvite: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1496" } });
  await measure(app, "1496 GuestInvite theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
