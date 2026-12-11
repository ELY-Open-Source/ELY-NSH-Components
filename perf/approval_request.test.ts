import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2552 ApprovalRequest: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2552" } });
  await measure(app, "2552 ApprovalRequest mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2552 APPROVALREQUEST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
