import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0103 Divider: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0103" } });
  await measure(app, "0103 Divider mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0103 DIVIDER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
