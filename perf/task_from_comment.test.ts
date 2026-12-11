import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1473 TaskFromComment: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1473" } });
  await measure(app, "1473 TaskFromComment mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1473 TASKFROMCOMMENT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
