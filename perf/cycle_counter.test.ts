import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2344 CycleCounter: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2344" } });
  await measure(app, "2344 CycleCounter mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2344 CYCLECOUNTER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
