import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1855 MessageReactions: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1855" } });
  await measure(app, "1855 MessageReactions mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1855 MESSAGEREACTIONS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
