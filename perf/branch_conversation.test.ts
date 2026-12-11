import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2545 BranchConversation: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2545" } });
  await measure(app, "2545 BranchConversation mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2545 BRANCHCONVERSATION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
