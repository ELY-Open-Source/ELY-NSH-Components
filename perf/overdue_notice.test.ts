import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0564 OverdueNotice: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0564" } });
  await measure(app, "0564 OverdueNotice mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0564 OVERDUENOTICE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
