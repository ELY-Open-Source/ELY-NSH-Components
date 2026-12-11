import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1533 FamilyMembers: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1533" } });
  await measure(app, "1533 FamilyMembers mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1533 FAMILYMEMBERS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
