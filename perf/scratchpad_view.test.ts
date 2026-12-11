import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2559 ScratchpadView: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2559" } });
  await measure(app, "2559 ScratchpadView mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2559 SCRATCHPADVIEW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
