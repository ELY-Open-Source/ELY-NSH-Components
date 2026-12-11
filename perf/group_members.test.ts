import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1901 GroupMembers: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1901" } });
  await measure(app, "1901 GroupMembers mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1901 GROUPMEMBERS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
