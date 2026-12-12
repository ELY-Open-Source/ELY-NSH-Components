import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1899 BlockedUsers: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1899" } });
  await measure(app, "1899 BlockedUsers theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
