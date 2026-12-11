import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0448 RestrictedListBadge: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0448" } });
  await measure(app, "0448 RestrictedListBadge mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0448 RESTRICTEDLISTBADGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
