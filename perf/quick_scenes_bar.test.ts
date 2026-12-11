import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1528 QuickScenesBar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1528" } });
  await measure(app, "1528 QuickScenesBar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1528 QUICKSCENESBAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
