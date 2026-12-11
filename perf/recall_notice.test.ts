import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1718 RecallNotice: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1718" } });
  await measure(app, "1718 RecallNotice mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1718 RECALLNOTICE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
