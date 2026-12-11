import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0842 QueueNumber: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0842" } });
  await measure(app, "0842 QueueNumber mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0842 QUEUENUMBER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
