import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0585 BranchLocator: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0585" } });
  await measure(app, "0585 BranchLocator mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0585 BRANCHLOCATOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
