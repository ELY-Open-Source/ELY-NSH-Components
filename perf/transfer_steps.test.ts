import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1754 TransferSteps: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1754" } });
  await measure(app, "1754 TransferSteps mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1754 TRANSFERSTEPS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
