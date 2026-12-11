import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0656 ReorderButton: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0656" } });
  await measure(app, "0656 ReorderButton mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0656 REORDERBUTTON");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
