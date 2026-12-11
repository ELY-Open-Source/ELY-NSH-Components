import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1715 KeyShare: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1715" } });
  await measure(app, "1715 KeyShare mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1715 KEYSHARE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
