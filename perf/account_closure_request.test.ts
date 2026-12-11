import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0588 AccountClosureRequest: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0588" } });
  await measure(app, "0588 AccountClosureRequest mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0588 ACCOUNTCLOSUREREQUEST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
