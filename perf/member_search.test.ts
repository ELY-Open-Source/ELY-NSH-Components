import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1917 MemberSearch: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1917" } });
  await measure(app, "1917 MemberSearch mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1917 MEMBERSEARCH");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
