import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0733 TaskQueue: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0733" } });
  await measure(app, "0733 TaskQueue mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0733 TASKQUEUE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
