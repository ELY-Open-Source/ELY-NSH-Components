import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2550 TaskProgressList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2550" } });
  await measure(app, "2550 TaskProgressList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2550 TASKPROGRESSLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
