import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1165 BranchSelector: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1165" } });
  await measure(app, "1165 BranchSelector mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1165 BRANCHSELECTOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
