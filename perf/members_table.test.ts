import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1083 MembersTable: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1083" } });
  await measure(app, "1083 MembersTable theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
