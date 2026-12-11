import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0734 WorkerAssignment: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0734" } });
  await measure(app, "0734 WorkerAssignment mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0734 WORKERASSIGNMENT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
