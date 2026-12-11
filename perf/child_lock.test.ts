import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1686 ChildLock: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1686" } });
  await measure(app, "1686 ChildLock mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1686 CHILDLOCK");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
