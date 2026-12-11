import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2574 MemoryViewer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2574" } });
  await measure(app, "2574 MemoryViewer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2574 MEMORYVIEWER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
