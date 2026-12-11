import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2575 MemoryEditor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2575" } });
  await measure(app, "2575 MemoryEditor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2575 MEMORYEDITOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
