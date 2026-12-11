import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1371 QueueList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1371" } });
  await measure(app, "1371 QueueList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1371 QUEUELIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
