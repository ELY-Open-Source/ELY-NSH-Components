import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1891 VerifiedBadge: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1891" } });
  await measure(app, "1891 VerifiedBadge mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1891 VERIFIEDBADGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
