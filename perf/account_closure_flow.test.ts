import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0474 AccountClosureFlow: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0474" } });
  await measure(app, "0474 AccountClosureFlow mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0474 ACCOUNTCLOSUREFLOW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
