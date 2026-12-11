import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0819 FamilyMemberSwitcher: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0819" } });
  await measure(app, "0819 FamilyMemberSwitcher mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0819 FAMILYMEMBERSWITCHER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
