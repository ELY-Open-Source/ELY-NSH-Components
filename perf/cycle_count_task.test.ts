import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0732 CycleCountTask: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0732" } });
  await measure(app, "0732 CycleCountTask mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0732 CYCLECOUNTTASK");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
