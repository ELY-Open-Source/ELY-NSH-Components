import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1517 FridgePanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1517" } });
  await measure(app, "1517 FridgePanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1517 FRIDGEPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
